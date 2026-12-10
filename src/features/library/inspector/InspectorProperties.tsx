import { useId } from "react";
import { inspectorFieldClass } from "./InspectorParts";

const pathFieldClass = `${inspectorFieldClass} font-mono text-[11px]`;

export function InspectorProperties({
  executable,
  workingDirectory,
  launchOptions,
  onExecutableChange,
  onWorkingDirectoryChange,
  onLaunchOptionsChange,
}: {
  executable: string;
  workingDirectory: string;
  launchOptions: string;
  onExecutableChange: (value: string) => void;
  onWorkingDirectoryChange: (value: string) => void;
  onLaunchOptionsChange: (value: string) => void;
}) {
  const executableId = useId();
  const workingDirectoryId = useId();
  const launchOptionsId = useId();

  return (
    <div className="space-y-2.5">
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
          className={`mt-1 ${pathFieldClass}`}
        />
      </div>
    </div>
  );
}
