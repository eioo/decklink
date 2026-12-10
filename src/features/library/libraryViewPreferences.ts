import { useEffect, useState } from "react";

export type LibraryView = "grid" | "list";
export type LibraryDensity = "compact" | "normal" | "large";
export type LibrarySort = "title-asc" | "title-desc" | "status";

export type LibraryViewPreferences = {
  view: LibraryView;
  density: LibraryDensity;
  sort: LibrarySort;
};

export const defaultLibraryViewPreferences: LibraryViewPreferences = {
  view: "grid",
  density: "normal",
  sort: "title-asc",
};

export const densityCardWidth: Record<LibraryDensity, number> = {
  compact: 144,
  normal: 196,
  large: 220,
};

export const densityLabel: Record<LibraryDensity, string> = {
  compact: "Compact",
  normal: "Normal",
  large: "Large",
};

export const sortLabel: Record<LibrarySort, string> = {
  "title-asc": "Name A–Z",
  "title-desc": "Name Z–A",
  status: "Status",
};

const storageKey = "decklink.library.viewPreferences";

function parse(value: string | null): LibraryViewPreferences {
  if (!value) {
    return defaultLibraryViewPreferences;
  }
  try {
    const parsed = JSON.parse(value) as Partial<LibraryViewPreferences>;
    return {
      view: parsed.view === "list" ? "list" : "grid",
      density:
        parsed.density === "compact" || parsed.density === "large"
          ? parsed.density
          : "normal",
      sort:
        parsed.sort === "title-desc" || parsed.sort === "status"
          ? parsed.sort
          : "title-asc",
    };
  } catch {
    return defaultLibraryViewPreferences;
  }
}

export function useLibraryViewPreferences() {
  const [preferences, setPreferences] = useState<LibraryViewPreferences>(() => {
    try {
      return parse(window.localStorage.getItem(storageKey));
    } catch {
      return defaultLibraryViewPreferences;
    }
  });

  useEffect(() => {
    try {
      window.localStorage.setItem(storageKey, JSON.stringify(preferences));
    } catch {
      // Preferences are a convenience; storage may be unavailable in tests.
    }
  }, [preferences]);

  return {
    preferences,
    setView: (view: LibraryView) =>
      setPreferences((previous) => ({ ...previous, view })),
    setDensity: (density: LibraryDensity) =>
      setPreferences((previous) => ({ ...previous, density })),
    setSort: (sort: LibrarySort) =>
      setPreferences((previous) => ({ ...previous, sort })),
  };
}
