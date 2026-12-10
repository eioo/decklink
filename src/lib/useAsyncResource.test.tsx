import { act, renderHook, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { useAsyncResource } from "./useAsyncResource";

describe("useAsyncResource", () => {
  it("reports a load error and recovers on reload", async () => {
    const load = vi
      .fn<() => Promise<string>>()
      .mockRejectedValueOnce(new Error("IPC unavailable"))
      .mockResolvedValue("loaded");

    const { result } = renderHook(() =>
      useAsyncResource(load, { fallback: "Could not load the resource." }),
    );

    await waitFor(() => expect(result.current.error).toBe("IPC unavailable"));
    expect(result.current.loading).toBe(false);
    expect(result.current.data).toBeNull();

    act(() => result.current.reload());
    await waitFor(() => expect(result.current.data).toBe("loaded"));

    expect(result.current.error).toBeNull();
    expect(result.current.loading).toBe(false);
    expect(load).toHaveBeenCalledTimes(2);
  });

  it("uses the fallback when the rejection has no message", async () => {
    const load = vi.fn(async () => {
      throw {};
    });

    const { result } = renderHook(() =>
      useAsyncResource(load, { fallback: "Could not load the resource." }),
    );

    await waitFor(() =>
      expect(result.current.error).toBe("Could not load the resource."),
    );
  });
});
