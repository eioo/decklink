import { useCallback, useEffect, useState } from "react";
import { useScanRoots } from "../discovery/useScanRoots";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { DiscoverySnapshot, ScanJob } from "../../types/discovery";
import type { CandidateEdit, LibrarySnapshot } from "../../types/library";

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
    },
    candidates: snapshot.candidates,
    scannedAt: snapshot.scannedAt,
    warnings: snapshot.warnings,
  };
}

export function useLibrary(api: DeckLinkApi) {
  const [state, setState] = useState<LibraryState>(initialState);
  const [reloadToken, setReloadToken] = useState(0);
  const roots = useScanRoots(api);
  const [job, setJob] = useState<ScanJob | null>(null);
  const [scanError, setScanError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    void api
      .listLibrary()
      .then((library) => {
        if (active) {
          setState({ library, loading: false, error: null });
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
  }, [api, reloadToken]);

  const applyScanStatus = useCallback(
    async (status: ScanJob) => {
      if (status.snapshot) {
        let library: LibrarySnapshot;
        try {
          library = await api.listLibrary();
        } catch {
          library = libraryFromSnapshot(status.snapshot);
        }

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
      } else {
        setScanError(status.error ?? "The scan stopped before returning results.");
      }
    },
    [api],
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

  const applyLibrary = useCallback((library: LibrarySnapshot, message: string) => {
    setState({ library, loading: false, error: null });
    setScanError(null);
    setNotice(message);
  }, []);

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
    addRoot: roots.addRoot,
    removeRoot: roots.removeRoot,
    reloadRoots: roots.reload,
    startScan,
    cancelScan,
    addExecutable,
    saveCandidate,
    removeManualCandidate,
    scanning,
    progress: job?.progress ?? null,
    scanError,
    notice,
  };
}
