import { useCallback, useEffect, useRef, useState } from "react";
import { useScanRoots } from "../discovery/useScanRoots";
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

function libraryFromSnapshot(snapshot: DiscoverySnapshot): LibrarySnapshot {
  return {
    target: {
      installationId: "local",
      accountId: "local",
      label: "Local folders",
      confirmed: false,
    },
    candidates: snapshot.candidates,
    installations: snapshot.installations,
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

export function useLibrary(api: DeckLinkApi) {
  const [state, setState] = useState<LibraryState>(initialState);
  const [reloadToken, setReloadToken] = useState(0);
  const roots = useScanRoots(api);
  const [job, setJob] = useState<ScanJob | null>(null);
  const [scanError, setScanError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const libraryRef = useRef<LibrarySnapshot | null>(null);

  const saveInstallation = useCallback(
    async (edit: InstallationEdit) => {
      const library = await api.updateInstallation(edit);
      setState({ library, loading: false, error: null });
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
      setState({ library, loading: false, error: null });
      setNotice("Steam PICS validation finished.");
      return validations;
    },
    [api],
  );

  useEffect(() => {
    libraryRef.current = state.library;
  }, [state.library]);

  const applyLiveStatus = useCallback(
    (library: LibrarySnapshot) => {
      void withLiveSteamStatus(api, library).then((enriched) => {
        if (enriched === library) {
          return;
        }
        setState((previous) =>
          previous.library === library
            ? { ...previous, library: enriched }
            : previous,
        );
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
      if (status.snapshot) {
        let library: LibrarySnapshot;
        try {
          library = await api.listLibrary();
        } catch {
          library = libraryFromSnapshot(status.snapshot);
        }
        library = mergeKnownInSteam(libraryRef.current, library);

        setState({
          library,
          loading: false,
          error: null,
        });
        setScanError(null);
        setNotice(
          status.state === "cancelled"
            ? "Scan cancelled. Any results found before cancellation are shown."
            : status.snapshot.truncated
              ? "Scan finished after reaching a safety limit. Narrow the folders and scan again if games are missing."
              : `Scan finished: ${status.snapshot.candidates.length} ${
                  status.snapshot.candidates.length === 1
                    ? "candidate"
                    : "candidates"
                }.`,
        );
        applyLiveStatus(library);
      } else {
        setScanError(status.error ?? "The scan stopped before returning results.");
      }
    },
    [api, applyLiveStatus],
  );

  useEffect(() => {
    if (!job || job.state !== "running") {
      return;
    }

    let active = true;
    let timer: number | undefined;
    const jobId = job.jobId;

    async function poll() {
      try {
        const status = await api.getScanStatus(jobId);
        if (!active) {
          return;
        }

        setJob(status);

        if (status.state === "running") {
          timer = window.setTimeout(poll, 500);
          return;
        }

        await applyScanStatus(status);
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
  }, [api, applyScanStatus, job]);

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
      const merged = mergeKnownInSteam(libraryRef.current, library);
      setState({ library: merged, loading: false, error: null });
      setScanError(null);
      setNotice(message);
      applyLiveStatus(merged);
    },
    [applyLiveStatus],
  );

  const addExecutable = useCallback(
    async (path: string) => {
      const library = await api.addManualExecutable(path);
      applyLibrary(library, "Executable added to the library.");
    },
    [api, applyLibrary],
  );

  const saveCandidate = useCallback(
    async (edit: CandidateEdit) => {
      const library = await api.updateCandidate(edit);
      applyLibrary(library, `Saved ${edit.title.trim()}.`);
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
    setNotice(null);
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
    if (!job || job.state !== "running") {
      return;
    }
    try {
      await api.cancelScan(job.jobId);
      setNotice("Cancelling scan…");
    } catch (error) {
      setScanError(errorMessage(error, "Could not cancel the scan."));
    }
  }, [api, job]);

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
    addExecutable,
    saveCandidate,
    saveInstallation,
    validateInstallations,
    removeManualCandidate,
    markImported,
    scanning,
    progress: job?.progress ?? null,
    scanError,
    notice,
  };
}
