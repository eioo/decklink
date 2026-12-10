import { useCallback, useEffect, useState } from "react";
import type { ScanRootsController } from "../discovery/useScanRoots";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import { executableKey } from "../../lib/identity";
import type { DiscoverySnapshot, ScanJob } from "../../types/discovery";
import type {
  CandidateEdit,
  InstallationEdit,
  LibrarySnapshot,
  SteamIdentityRequest,
  SteamIdentityValidation,
} from "../../types/library";

type LibraryState = {
  library: LibrarySnapshot | null;
  loading: boolean;
  error: string | null;
};

const initialState: LibraryState = {
  library: null,
  loading: true,
  error: null,
};

function libraryFromSnapshot(
  snapshot: DiscoverySnapshot,
  previous: LibrarySnapshot | null,
): LibrarySnapshot {
  // A scan only replaces discovery data. Keep the live target and the
  // shortcuts/matches that only the library endpoint can provide.
  return {
    target: previous?.target ?? {
      installationId: "local",
      accountId: "local",
      label: "Local folders",
      confirmed: false,
    },
    candidates: snapshot.candidates,
    installations: snapshot.installations ?? previous?.installations ?? [],
    shortcuts: previous?.shortcuts ?? [],
    shortcutMatches: previous?.shortcutMatches ?? [],
    scannedAt: snapshot.scannedAt,
    warnings: snapshot.warnings,
  };
}

async function withLiveSteamStatus(
  api: DeckLinkApi,
  library: LibrarySnapshot,
): Promise<LibrarySnapshot> {
  if (
    !library.candidates.some(
      (candidate) =>
        candidate.status === "discovered" ||
        candidate.status === "in-steam" ||
        candidate.status === "conflict",
    )
  ) {
    return library;
  }

  try {
    const live = await api.listLiveShortcuts();
    const executables = new Set(
      live.shortcuts.map((shortcut) => executableKey(shortcut.executable)),
    );
    const hasInSteam = library.candidates.some(
      (candidate) => candidate.status === "in-steam",
    );
    // A successful live list is authoritative, but only reconcile removals
    // when the list is non-empty and every entry has a readable executable.
    // That avoids clearing statuses while Steam is still populating details.
    const canReconcile =
      !library.target.confirmed &&
      live.warnings.length === 0 &&
      live.shortcuts.every(
        (shortcut) => executableKey(shortcut.executable).length > 0,
      ) &&
      (live.shortcuts.length > 0 || !hasInSteam);

    let changed = false;
    const candidates = library.candidates.map((candidate) => {
      if (
        candidate.status !== "discovered" &&
        candidate.status !== "in-steam" &&
        candidate.status !== "conflict"
      ) {
        return candidate;
      }

      const isLive = executables.has(executableKey(candidate.executable));
      if (isLive) {
        if (candidate.status === "in-steam") {
          return candidate;
        }
        changed = true;
        return { ...candidate, status: "in-steam" as const };
      }

      if (candidate.status === "in-steam" && canReconcile) {
        changed = true;
        return { ...candidate, status: "discovered" as const };
      }

      return candidate;
    });

    return changed ? { ...library, candidates } : library;
  } catch {
    // Live Steam is optional. Keep the library usable when it is closed or
    // its debugging interface is unavailable.
    return library;
  }
}

function mergeKnownInSteam(
  previous: LibrarySnapshot | null,
  next: LibrarySnapshot,
): LibrarySnapshot {
  if (!previous) {
    return next;
  }

  const inSteam = new Set(
    previous.candidates
      .filter((candidate) => candidate.status === "in-steam")
      .map((candidate) => executableKey(candidate.executable)),
  );
  if (inSteam.size === 0) {
    return next;
  }

  let changed = false;
  const candidates = next.candidates.map((candidate) => {
    if (
      candidate.status !== "discovered" ||
      !inSteam.has(executableKey(candidate.executable))
    ) {
      return candidate;
    }
    changed = true;
    return { ...candidate, status: "in-steam" as const };
  });

  return changed ? { ...next, candidates } : next;
}

function mergeLiveStatus(
  previous: LibrarySnapshot,
  base: LibrarySnapshot,
  enriched: LibrarySnapshot,
): LibrarySnapshot {
  if (enriched === base) {
    return previous;
  }

  const before = new Map(
    base.candidates.map((candidate) => [candidate.id, candidate.status]),
  );
  const after = new Map(
    enriched.candidates.map((candidate) => [candidate.id, candidate.status]),
  );

  let changed = false;
  const candidates = previous.candidates.map((candidate) => {
    const from = before.get(candidate.id);
    const to = after.get(candidate.id);
    if (from === undefined || to === undefined || from === to) {
      return candidate;
    }
    // A concurrent mutation or optimistic update owns the current status.
    if (candidate.status !== from) {
      return candidate;
    }
    changed = true;
    return { ...candidate, status: to };
  });

  return changed ? { ...previous, candidates } : previous;
}

export function useLibrary(api: DeckLinkApi, roots: ScanRootsController) {
  const [state, setState] = useState<LibraryState>(initialState);
  const [reloadToken, setReloadToken] = useState(0);
  const [job, setJob] = useState<ScanJob | null>(null);
  const [cancellingJobId, setCancellingJobId] = useState<string | null>(null);
  const [scanError, setScanError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const saveInstallation = useCallback(
    async (edit: InstallationEdit) => {
      const library = await api.updateInstallation(edit);
      setState((previous) => ({
        library: mergeKnownInSteam(previous.library, library),
        loading: false,
        error: null,
      }));
      setNotice("Installation decisions saved.");
      return library;
    },
    [api],
  );

  const validateInstallations = useCallback(
    async (
      requests: SteamIdentityRequest[],
    ): Promise<SteamIdentityValidation[]> => {
      const validations = await api.validateSteamIdentities(requests);
      const library = await api.listLibrary();
      setState((previous) => ({
        library: mergeKnownInSteam(previous.library, library),
        loading: false,
        error: null,
      }));
      setNotice("Steam PICS validation finished.");
      return validations;
    },
    [api],
  );

  const applyLiveStatus = useCallback(
    (library: LibrarySnapshot) => {
      void withLiveSteamStatus(api, library).then((enriched) => {
        if (enriched === library) {
          return;
        }
        setState((previous) => {
          if (!previous.library) {
            return previous;
          }
          // `enriched` is based on the raw result. Compare it with the merge
          // that preserves optimistic in-Steam statuses so a live removal can
          // still clear a status that arrived from the previous snapshot.
          const base = mergeKnownInSteam(previous.library, library);
          return {
            ...previous,
            library: mergeLiveStatus(previous.library, base, enriched),
          };
        });
      });
    },
    [api],
  );

  useEffect(() => {
    let active = true;

    void api
      .listLibrary()
      .then((library) => {
        if (active) {
          setState({ library, loading: false, error: null });
          applyLiveStatus(library);
        }
      })
      .catch((error: unknown) => {
        if (active) {
          setState({
            library: null,
            loading: false,
            error: errorMessage(error, "The library could not be loaded."),
          });
        }
      });

    return () => {
      active = false;
    };
  }, [api, applyLiveStatus, reloadToken]);

  const applyScanStatus = useCallback(
    async (status: ScanJob) => {
      const snapshot = status.snapshot;
      if (snapshot) {
        let library: LibrarySnapshot | null = null;
        try {
          library = await api.listLibrary();
        } catch {
          library = null;
        }

        setState((previous) => ({
          library: mergeKnownInSteam(
            previous.library,
            library ?? libraryFromSnapshot(snapshot, previous.library),
          ),
          loading: false,
          error: null,
        }));
        setScanError(null);
        setNotice(
          status.state === "cancelled"
            ? "Scan cancelled. Any results found before cancellation are shown."
            : snapshot.truncated
              ? "Scan finished after reaching a safety limit. Narrow the folders and scan again if games are missing."
              : `Scan finished: ${snapshot.candidates.length} ${
                  snapshot.candidates.length === 1
                    ? "candidate"
                    : "candidates"
                }.`,
        );
        if (library) {
          applyLiveStatus(library);
        }
      } else {
        setScanError(status.error ?? "The scan stopped before returning results.");
      }
    },
    [api, applyLiveStatus],
  );

  const scanJobId = job?.jobId ?? null;
  const scanJobState = job?.state ?? null;

  useEffect(() => {
    if (!scanJobId || scanJobState !== "running") {
      return;
    }

    const jobId = scanJobId;
    let active = true;
    let timer: number | undefined;

    async function poll() {
      try {
        const status = await api.getScanStatus(jobId);
        if (!active) {
          return;
        }

        if (status.state === "running") {
          setJob(status);
          timer = window.setTimeout(poll, 500);
          return;
        }

        await applyScanStatus(status);
        if (active) setJob(status);
      } catch (error) {
        if (active) {
          setScanError(errorMessage(error, "Could not read scan progress."));
        }
      }
    }

    timer = window.setTimeout(poll, 300);

    return () => {
      active = false;
      if (timer !== undefined) {
        window.clearTimeout(timer);
      }
    };
  }, [api, applyScanStatus, scanJobId, scanJobState]);

  const reload = useCallback(() => {
    setState((previous) => ({
      library: previous.library,
      loading: true,
      error: null,
    }));
    setReloadToken((token) => token + 1);
  }, []);

  const applyLibrary = useCallback(
    (library: LibrarySnapshot, message: string) => {
      setState((previous) => ({
        library: mergeKnownInSteam(previous.library, library),
        loading: false,
        error: null,
      }));
      setScanError(null);
      setNotice(message);
      applyLiveStatus(library);
    },
    [applyLiveStatus],
  );

  const saveCandidate = useCallback(
    async (edit: CandidateEdit) => {
      const library = await api.updateCandidate(edit);
      applyLibrary(library, `Saved ${edit.title.trim()}.`);
      return library.candidates.find((candidate) => candidate.id === edit.id);
    },
    [api, applyLibrary],
  );

  const removeManualCandidate = useCallback(
    async (id: string) => {
      const library = await api.removeManualCandidate(id);
      applyLibrary(library, "Manual selection removed.");
    },
    [api, applyLibrary],
  );

  const markImported = useCallback((ids: ReadonlySet<string>) => {
    if (ids.size === 0) {
      return;
    }

    setState((previous) => {
      if (!previous.library) {
        return previous;
      }
      return {
        ...previous,
        library: {
          ...previous.library,
          candidates: previous.library.candidates.map((candidate) =>
            ids.has(candidate.id)
              ? { ...candidate, status: "in-steam" as const }
              : candidate,
          ),
        },
      };
    });
    setNotice(
      `Added ${ids.size} ${ids.size === 1 ? "game" : "games"} to Steam.`,
    );
  }, []);

  const startScan = useCallback(async () => {
    if (roots.roots.length === 0) {
      setScanError("Add and approve a folder before scanning.");
      return;
    }

    setScanError(null);
    setCancellingJobId(null);
    try {
      const started = await api.startScan(roots.roots.map((root) => root.id));
      setJob(started);
      if (started.state !== "running") {
        void applyScanStatus(started);
      }
    } catch (error) {
      setScanError(errorMessage(error, "Could not start the scan."));
    }
  }, [api, applyScanStatus, roots.roots]);

  const cancelScan = useCallback(async () => {
    if (!job || job.state !== "running" || cancellingJobId === job.jobId) {
      return;
    }
    setCancellingJobId(job.jobId);
    try {
      await api.cancelScan(job.jobId);
    } catch (error) {
      setCancellingJobId((current) => current === job.jobId ? null : current);
      setScanError(errorMessage(error, "Could not cancel the scan."));
    }
  }, [api, cancellingJobId, job]);

  const scanning = job?.state === "running";

  return {
    ...state,
    reload,
    roots: roots.roots,
    rootsLoading: roots.loading,
    rootsError: roots.error,
    rootsBusy: roots.busy,
    clearRootsError: roots.clearError,
    addRoot: roots.addRoot,
    removeRoot: roots.removeRoot,
    reloadRoots: roots.reload,
    startScan,
    cancelScan,
    saveCandidate,
    saveInstallation,
    validateInstallations,
    removeManualCandidate,
    markImported,
    scanning,
    cancellingScan: scanning && cancellingJobId === job.jobId,
    progress: job?.progress ?? null,
    scanError,
    notice,
  };
}
