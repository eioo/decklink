import type { ReactNode } from "react";
import { Button } from "../../components/Button";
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
  missingArtwork: boolean;
  onToggleMissingArtwork: () => void;
  artworkFilterUnavailable: boolean;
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
      className={`flex size-10 items-center justify-center rounded px-2 text-xs font-medium transition-colors ${
        pressed ? "bg-raised text-accent" : "text-fg-muted hover:bg-surface hover:text-fg"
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
  missingArtwork,
  onToggleMissingArtwork,
  artworkFilterUnavailable,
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
}: LibraryToolbarProps) {
  return (
    <div className="shrink-0 border-b border-line-subtle bg-window px-4 py-3 md:px-6">
      <div className="mx-auto flex w-full max-w-[1500px] flex-wrap items-center gap-x-5 gap-y-5">
        <div className="flex flex-[1_1_510px] flex-wrap items-center gap-2">
          <SearchField
            value={query}
            onChange={onQueryChange}
            className="relative w-full min-w-[180px] sm:w-auto sm:flex-1 sm:max-w-[320px]"
          />

          <Select
            aria-label="Game status"
            value={filter}
            onChange={(event) => onFilterChange(event.target.value as LibraryFilter)}
          >
            {libraryFilters.map((option) => (
              <option key={option.id} value={option.id}>
                {option.label}
              </option>
            ))}
          </Select>
          <Button
            variant={missingArtwork ? "ghost" : "secondary"}
            className={missingArtwork ? "border border-accent bg-raised text-accent" : ""}
            aria-pressed={missingArtwork}
            aria-description="Show games with no artwork saved in DeckLink"
            title={
              artworkFilterUnavailable
                ? "Saved artwork is not available yet"
                : "Show games with no artwork saved in DeckLink"
            }
            disabled={artworkFilterUnavailable && !missingArtwork}
            onClick={onToggleMissingArtwork}
          >
            <Icon name={missingArtwork ? "check" : "image"} className="size-4" />
            Missing artwork
          </Button>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <p
            role="status"
            className="min-w-[7ch] text-right text-[11px] text-fg-muted tabular-nums whitespace-nowrap"
          >
            {shownCount} shown
          </p>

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
            onChange={(event) => onDensityChange(event.target.value as LibraryDensity)}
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
            className="flex h-10 items-center rounded-md bg-sunken outline-1 -outline-offset-1 outline-line"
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
                label: reportOpen ? "Hide discovery report" : "Discovery report",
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
