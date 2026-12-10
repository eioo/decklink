import { useId } from "react";
import { Select } from "../../../components/Select";
import type { CompatibilityTool } from "../../../types/steam";

export function InspectorCompatibility({
  value,
  tools,
  error,
  onChange,
}: {
  value: string;
  tools: CompatibilityTool[];
  error: string | null;
  onChange: (value: string) => void;
}) {
  const id = useId();
  const options =
    value && !tools.some((tool) => tool.id === value)
      ? [{ id: value, label: `Saved (${value})` }, ...tools]
      : tools;

  return (
    <div>
      <label htmlFor={id} className="mb-1 block text-[11px] font-medium text-fg-muted">
        Steam compatibility
      </label>
      <Select id={id} value={value} onChange={(event) => onChange(event.currentTarget.value)}>
        <option value="">Steam default</option>
        {options.map((tool) => (
          <option key={tool.id} value={tool.id}>
            {tool.label}
          </option>
        ))}
      </Select>
      {error ? (
        <p className="mt-1 text-[11px] leading-relaxed text-danger">{error}</p>
      ) : (
        <p className="mt-1 text-[11px] text-fg-faint">
          Used when importing into a running Steam client.
        </p>
      )}
    </div>
  );
}
