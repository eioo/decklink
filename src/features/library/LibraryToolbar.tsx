import type { ReactNode } from "react";
import { DropdownMenu } from "../../components/DropdownMenu";
import { SearchField } from "../../components/SearchField";
import { Select } from "../../components/Select";
import type { LibraryFilter } from "./libraryFilters";
import { libraryFilters } from "./libraryFilters";
import {
  densityLabel,
  sortLabel,
  type LibraryDensity,
  type LibrarySort,
  type LibraryView,
} from "./libraryViewPreferences";
import { Icon } from "../../components/Icon";

type LibraryToolbarProps = {
  query: string;
  onQueryChange: (value: string) => void;
  filter: LibraryFilter;
  onFilterChange: (filter: LibraryFilter) => void;
  view: LibraryView;
  onViewChange: (view: LibraryView) => void;
  density: LibraryDensity;
  onDensityChange: (density: LibraryDensity) => void;
  sort: LibrarySort;
  onSortChange: (sort: LibrarySort) => void;
  showAuxiliary: boolean;
  onToggleAuxiliary: () => void;
  reportOpen: boolean;
  onToggleReport: () => void;
  shownCount: number;
  filtersActive: boolean;
};

function Segment({
  label,
  pressed,
  onClick,
  children,
}: {
  label: string;
  pressed: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-pressed={pressed}
      aria-label={label}
      title={label}
      onClick={onClick}
      className={`flex min-w-10 items-center justify-center gap-1.5 rounded px-3 text-xs font-medium transition-colors ${
        pressed
          ? "bg-raised text-accent"
          : "text-fg-muted hover:bg-surface hover:text-fg"
      }`}
    >
      {children}
    </button>
  );
}

export function LibraryToolbar({
  query,
  onQueryChange,
  filter,
  onFilterChange,
  view,
  onViewChange,
  density,
  onDensityChange,
  sort,
  onSortChange,
  showAuxiliary,
  onToggleAuxiliary,
  reportOpen,
  onToggleReport,
  shownCount,
  filtersActive,
}: LibraryToolbarProps) {
  return (
    <div className="shrink-0 border-b border-line-subtle bg-window px-4 py-3 md:px-6">
      <div className="mx-auto flex w-full max-w-[1500px] flex-wrap items-center gap-x-2 gap-y-5">
        <div className="flex w-full min-w-0 flex-wrap items-center gap-2 xl:w-auto xl:flex-1">
          <SearchField
            value={query}
            onChange={onQueryChange}
            className="relative w-full min-w-[180px] sm:w-auto sm:flex-1 sm:max-w-[320px]"
          />

          <div
            role="group"
            aria-label="Filter library"
            className="flex h-10 shrink-0 items-stretch gap-1"
          >
            {libraryFilters.map((option) => (
              <button
                key={option.id}
                type="button"
                aria-pressed={filter === option.id}
                onClick={() => onFilterChange(option.id)}
                className={`flex items-center rounded-md px-3 text-xs font-medium whitespace-nowrap transition-colors ${
                  filter === option.id
                    ? "bg-raised text-accent"
                    : "text-fg-muted hover:bg-surface hover:text-fg"
                }`}
              >
                {option.label}
              </button>
            ))}
          </div>
        </div>

        <div className="ml-auto flex flex-wrap items-center gap-2">
          {filtersActive ? (
            <p className="text-[11px] text-fg-faint">{shownCount} shown</p>
          ) : null}

          <Select
            aria-label="Sort library"
            value={sort}
            onChange={(event) => onSortChange(event.target.value as LibrarySort)}
            className="w-[128px]"
          >
            {(Object.keys(sortLabel) as LibrarySort[]).map((value) => (
              <option key={value} value={value}>
                {sortLabel[value]}
              </option>
            ))}
          </Select>

          <Select
            aria-label="Library density"
            value={density}
            onChange={(event) =>
              onDensityChange(event.target.value as LibraryDensity)
            }
            className="w-[112px]"
          >
            {(Object.keys(densityLabel) as LibraryDensity[]).map((value) => (
              <option key={value} value={value}>
                {densityLabel[value]}
              </option>
            ))}
          </Select>

          <div
            role="group"
            aria-label="Library view"
            className="flex h-10 items-center rounded-md bg-sunken p-0.5 outline-1 -outline-offset-1 outline-line"
          >
            <Segment
              label="Grid view"
              pressed={view === "grid"}
              onClick={() => onViewChange("grid")}
            >
              <Icon name="grid" className="size-[18px]" />
            </Segment>
            <Segment
              label="List view"
              pressed={view === "list"}
              onClick={() => onViewChange("list")}
            >
              <Icon name="list" className="size-[18px]" />
            </Segment>
          </div>

          <DropdownMenu
            label="More library actions"
            icon="more"
            iconOnly
            items={[
              {
                id: "report",
                label: reportOpen
                  ? "Hide discovery report"
                  : "Discovery report",
                icon: "list",
                detail: "Targets, identity, PICS and evidence",
                onSelect: onToggleReport,
              },
              {
                id: "helpers",
                label: showAuxiliary ? "Hide helpers" : "Show helpers",
                icon: "hard-drive",
                detail: "Launchers, tools and ignored executables",
                onSelect: onToggleAuxiliary,
              },
            ]}
          />
        </div>
      </div>
    </div>
  );
}
