import { useId } from "react";

const fieldClass =
  "h-10 w-full rounded-md border border-line bg-window px-3 text-[13px] text-fg placeholder:text-fg-faint hover:border-line-hover focus:border-accent";
const pathFieldClass = `${fieldClass} font-mono text-[11px]`;

export function InspectorProperties({
  title,
  executable,
  workingDirectory,
  launchOptions,
  onTitleChange,
  onExecutableChange,
  onWorkingDirectoryChange,
  onLaunchOptionsChange,
}: {
  title: string;
  executable: string;
  workingDirectory: string;
  launchOptions: string;
  onTitleChange: (value: string) => void;
  onExecutableChange: (value: string) => void;
  onWorkingDirectoryChange: (value: string) => void;
  onLaunchOptionsChange: (value: string) => void;
}) {
  const titleId = useId();
  const executableId = useId();
  const workingDirectoryId = useId();
  const launchOptionsId = useId();

  return (
    <div className="space-y-2.5">
      <div>
        <label
          htmlFor={titleId}
          className="text-[11px] font-medium text-fg-muted"
        >
          Display name
        </label>
        <input
          id={titleId}
          value={title}
          onChange={(event) => onTitleChange(event.target.value)}
          maxLength={120}
          className={`mt-1 ${fieldClass}`}
        />
      </div>

      <div>
        <label
          htmlFor={executableId}
          className="text-[11px] font-medium text-fg-muted"
        >
          Executable
        </label>
        <input
          id={executableId}
          value={executable}
          onChange={(event) => onExecutableChange(event.target.value)}
          spellCheck={false}
          className={`mt-1 ${pathFieldClass}`}
        />
      </div>

      <div>
        <label
          htmlFor={workingDirectoryId}
          className="text-[11px] font-medium text-fg-muted"
        >
          Working directory
        </label>
        <input
          id={workingDirectoryId}
          value={workingDirectory}
          onChange={(event) => onWorkingDirectoryChange(event.target.value)}
          spellCheck={false}
          className={`mt-1 ${pathFieldClass}`}
        />
      </div>

      <div>
        <label
          htmlFor={launchOptionsId}
          className="text-[11px] font-medium text-fg-muted"
        >
          Launch arguments{" "}
          <span className="font-normal text-fg-faint">(optional)</span>
        </label>
        <input
          id={launchOptionsId}
          value={launchOptions}
          onChange={(event) => onLaunchOptionsChange(event.target.value)}
          maxLength={1024}
          spellCheck={false}
          placeholder="-windowed"
          className={`mt-1 ${pathFieldClass}`}
        />
      </div>
    </div>
  );
}
