import { useCallback, useEffect, useState } from "react";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import type { ScanRoot } from "../../types/discovery";

type ScanRootsState = {
  roots: ScanRoot[];
  loading: boolean;
  error: string | null;
};

const initialState: ScanRootsState = {
  roots: [],
  loading: true,
  error: null,
};

export function useScanRoots(api: DeckLinkApi) {
  const [state, setState] = useState<ScanRootsState>(initialState);
  const [reloadToken, setReloadToken] = useState(0);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let active = true;

    void api
      .listScanRoots()
      .then((roots) => {
        if (active) {
          setState({ roots, loading: false, error: null });
        }
      })
      .catch((error: unknown) => {
        if (active) {
          setState({
            roots: [],
            loading: false,
            error: errorMessage(error, "Could not load saved scan roots."),
          });
        }
      });

    return () => {
      active = false;
    };
  }, [api, reloadToken]);

  const reload = useCallback(() => {
    setState((previous) => ({
      roots: previous.roots,
      loading: true,
      error: null,
    }));
    setReloadToken((token) => token + 1);
  }, []);

  const clearError = useCallback(() => {
    setState((previous) =>
      previous.error === null ? previous : { ...previous, error: null },
    );
  }, []);

  const addRoot = useCallback(
    async (path: string) => {
      setBusy(true);
      try {
        const roots = await api.addScanRoot(path);
        setState({ roots, loading: false, error: null });
        return true;
      } catch (error) {
        setState((previous) => ({
          roots: previous.roots,
          loading: false,
          error: errorMessage(error, "Could not add that folder."),
        }));
        return false;
      } finally {
        setBusy(false);
      }
    },
    [api],
  );

  const removeRoot = useCallback(
    async (id: string) => {
      setBusy(true);
      try {
        const roots = await api.removeScanRoot(id);
        setState({ roots, loading: false, error: null });
        return true;
      } catch (error) {
        setState((previous) => ({
          roots: previous.roots,
          loading: false,
          error: errorMessage(error, "Could not remove that folder."),
        }));
        return false;
      } finally {
        setBusy(false);
      }
    },
    [api],
  );

  return { ...state, busy, reload, clearError, addRoot, removeRoot };
}
