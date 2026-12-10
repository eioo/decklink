import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useRef, useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { Dialog } from "./Dialog";

function Harness({ onClose }: { onClose?: () => void }) {
  const [open, setOpen] = useState(false);
  const firstRef = useRef<HTMLButtonElement>(null);
  const close = () => {
    setOpen(false);
    onClose?.();
  };

  return (
    <>
      <button type="button" onClick={() => setOpen(true)}>
        Open dialog
      </button>
      {open ? (
        <Dialog
          labelledBy="test-dialog-title"
          onClose={close}
          initialFocusRef={firstRef}
          header={
            <h2 id="test-dialog-title" className="px-5 py-3">
              Test dialog
            </h2>
          }
          bodyClassName="px-5 py-3"
          footer={
            <div className="px-5 py-3">
              <button type="button" onClick={close}>
                Cancel
              </button>
            </div>
          }
        >
          <button ref={firstRef} type="button">
            First action
          </button>
          <input aria-label="Middle field" />
          <button type="button">Last action</button>
        </Dialog>
      ) : null}
    </>
  );
}

describe("Dialog", () => {
  it("focuses the requested element on open and restores focus on close", async () => {
    const user = userEvent.setup();
    render(<Harness />);

    const trigger = screen.getByRole("button", { name: "Open dialog" });
    await user.click(trigger);

    expect(
      screen.getByRole("button", { name: "First action" }),
    ).toHaveFocus();

    await user.keyboard("{Escape}");

    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(trigger).toHaveFocus();
  });

  it("cycles Tab forward from the last control to the first", async () => {
    const user = userEvent.setup();
    render(<Harness />);
    await user.click(screen.getByRole("button", { name: "Open dialog" }));

    screen.getByRole("button", { name: "Cancel" }).focus();
    await user.tab();

    expect(
      screen.getByRole("button", { name: "First action" }),
    ).toHaveFocus();
  });

  it("cycles Shift+Tab backward from the first control to the last", async () => {
    const user = userEvent.setup();
    render(<Harness />);
    await user.click(screen.getByRole("button", { name: "Open dialog" }));

    await user.tab({ shift: true });

    expect(screen.getByRole("button", { name: "Cancel" })).toHaveFocus();
  });

  it("closes on Escape", async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    render(<Harness onClose={onClose} />);
    await user.click(screen.getByRole("button", { name: "Open dialog" }));

    await user.keyboard("{Escape}");

    expect(onClose).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("closes on backdrop mouse down", async () => {
    const user = userEvent.setup();
    const onClose = vi.fn();
    const { container } = render(<Harness onClose={onClose} />);
    await user.click(screen.getByRole("button", { name: "Open dialog" }));

    fireEvent.mouseDown(
      container.querySelector('[role="presentation"]') as HTMLElement,
    );

    expect(onClose).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });
});
