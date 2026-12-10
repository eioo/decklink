import { useCallback, useEffect, useState } from "react";
import { errorMessage } from "./errors";

type AsyncResourceState<T> = {
  data: T | null;
  loading: boolean;
  error: string | null;
};

type AsyncResourceOptions<T> = {
  fallback: string;
  initialData?: T | null;
};

export type AsyncResource<T> = AsyncResourceState<T> & {
  reload: () => void;
  clearError: () => void;
  replace: (data: T) => void;
  setError: (message: string | null) => void;
};

/**
 * Owns the repeated fetch/loading/error/reload shape used by read-only server
 * state. Domain mutations still live in the feature hook that calls it.
 */
export function useAsyncResource<T>(
  load: () => Promise<T>,
  { fallback, initialData = null }: AsyncResourceOptions<T>,
): AsyncResource<T> {
  const [state, setState] = useState<AsyncResourceState<T>>({
    data: initialData,
    loading: true,
    error: null,
  });
  const [reloadToken, setReloadToken] = useState(0);

  useEffect(() => {
    let active = true;

    void load()
      .then((data) => {
        if (active) {
          setState({ data, loading: false, error: null });
        }
      })
      .catch((caught: unknown) => {
        if (active) {
          setState({
            data: null,
            loading: false,
            error: errorMessage(caught, fallback),
          });
        }
      });

    return () => {
      active = false;
    };
  }, [fallback, load, reloadToken]);

  const reload = useCallback(() => {
    setState((previous) => ({
      data: previous.data,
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

  const replace = useCallback((data: T) => {
    setState({ data, loading: false, error: null });
  }, []);

  const setError = useCallback((message: string | null) => {
    setState((previous) => ({
      ...previous,
      loading: false,
      error: message,
    }));
  }, []);

  return { ...state, reload, clearError, replace, setError };
}
