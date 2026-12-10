import { useCallback, useState } from "react";
import type { DeckLinkApi } from "../../lib/ipc/contract";
import { errorMessage } from "../../lib/errors";
import { useAsyncResource } from "../../lib/useAsyncResource";
import type { ScanRoot } from "../../types/discovery";

export type ScanRootsController = {
  roots: ScanRoot[];
  loading: boolean;
  error: string | null;
  busy: boolean;
  reload: () => void;
  clearError: () => void;
  addRoot: (path: string) => Promise<boolean>;
  removeRoot: (id: string) => Promise<boolean>;
};

const noRoots: ScanRoot[] = [];

export function useScanRoots(api: DeckLinkApi): ScanRootsController {
  const load = useCallback(() => api.listScanRoots(), [api]);
  const resource = useAsyncResource(load, {
    fallback: "Could not load saved scan roots.",
    initialData: noRoots,
  });
  const { replace, setError } = resource;
  const [busy, setBusy] = useState(false);

  const addRoot = useCallback(
    async (path: string) => {
      setBusy(true);
      try {
        const roots = await api.addScanRoot(path);
        replace(roots);
        return true;
      } catch (error) {
        setError(errorMessage(error, "Could not add that folder."));
        return false;
      } finally {
        setBusy(false);
      }
    },
    [api, replace, setError],
  );

  const removeRoot = useCallback(
    async (id: string) => {
      setBusy(true);
      try {
        const roots = await api.removeScanRoot(id);
        replace(roots);
        return true;
      } catch (error) {
        setError(errorMessage(error, "Could not remove that folder."));
        return false;
      } finally {
        setBusy(false);
      }
    },
    [api, replace, setError],
  );

  return {
    roots: resource.data ?? noRoots,
    loading: resource.loading,
    error: resource.error,
    busy,
    reload: resource.reload,
    clearError: resource.clearError,
    addRoot,
    removeRoot,
  };
}
