import { isTauri } from "@tauri-apps/api/core";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { AppHeader } from "./AppHeader";

const { minimize, close, isMaximized, toggleMaximize, onResized } = vi.hoisted(() => ({
  minimize: vi.fn(async () => {}),
  close: vi.fn(async () => {}),
  isMaximized: vi.fn(async () => false),
  toggleMaximize: vi.fn(async () => {}),
  onResized: vi.fn<(handler: () => void) => Promise<() => void>>(),
}));

vi.mock("@tauri-apps/api/core", () => ({ isTauri: vi.fn() }));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize,
    close,
    isMaximized,
    toggleMaximize,
    onResized,
  }),
}));

it("keeps minimize, maximize, restore, and close keyboard-accessible", async () => {
  vi.mocked(isTauri).mockReturnValue(true);
  const unlisten = vi.fn();
  onResized.mockResolvedValue(unlisten);
  let maximized = false;
  isMaximized.mockImplementation(async () => maximized);
  toggleMaximize.mockImplementation(async () => {
    maximized = !maximized;
    onResized.mock.calls[0][0]();
  });
  const user = userEvent.setup();
  const { unmount } = render(<AppHeader status={null} loading={false} error={null} />);

  await user.tab();
  expect(screen.getByRole("button", { name: "Minimize DeckLink" })).toHaveFocus();
  await user.keyboard("{Enter}");
  expect(minimize).toHaveBeenCalledOnce();
  expect(close).not.toHaveBeenCalled();

  await user.tab();
  expect(screen.getByRole("button", { name: "Maximize DeckLink" })).toHaveFocus();
  await user.keyboard("{Enter}");
  expect(await screen.findByRole("button", { name: "Restore DeckLink" })).toHaveFocus();
  await user.keyboard("{Enter}");
  expect(await screen.findByRole("button", { name: "Maximize DeckLink" })).toHaveFocus();
  expect(toggleMaximize).toHaveBeenCalledTimes(2);

  await user.tab();
  expect(screen.getByRole("button", { name: "Close DeckLink" })).toHaveFocus();
  await user.keyboard("{Enter}");
  expect(close).toHaveBeenCalledOnce();
  unmount();
  await Promise.resolve();
  expect(unlisten).toHaveBeenCalledOnce();
});

it("does not offer native minimize in the browser preview", () => {
  vi.mocked(isTauri).mockReturnValue(false);
  render(<AppHeader status={null} loading={false} error={null} />);

  expect(screen.queryByRole("button", { name: "Minimize DeckLink" })).not.toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Maximize DeckLink" })).not.toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Close DeckLink" })).toBeVisible();
});
