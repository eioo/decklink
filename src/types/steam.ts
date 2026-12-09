export type SteamFlavor = "native" | "flatpak";

export type SteamAccount = {
  id: string;
  label: string;
  shortcutCount: number | null;
  readError: string | null;
};

export type SteamInstallation = {
  id: string;
  path: string;
  flavor: SteamFlavor;
  accounts: SteamAccount[];
};

export type SteamOverview = {
  installations: SteamInstallation[];
  warnings: string[];
};

export type CompatibilityTool = {
  id: string;
  label: string;
};

export type SteamCatalogPhase =
  | "idle"
  | "loading"
  | "checking"
  | "downloading"
  | "preparing"
  | "ready"
  | "error";

export type SteamCatalogStatus = {
  ready: boolean;
  count: number;
  hash: string | null;
  checkedAt: string | null;
  refreshing: boolean;
  phase: SteamCatalogPhase;
  downloadedBytes: number;
  totalBytes: number | null;
  lastError: string | null;
};

export type SteamCandidate = {
  appId: number;
  name: string;
  score: number;
  reason: string;
};

export type SteamResolution =
  | {
      kind: "matched";
      candidate: SteamCandidate;
      method:
        | "explicit"
        | "override"
        | "exact"
        | "normalized"
        | "compact"
        | "relaxed"
        | "fuzzy";
    }
  | { kind: "ambiguous"; candidates: SteamCandidate[] }
  | { kind: "notFound"; candidates: SteamCandidate[] }
  | { kind: "catalogUnavailable" };
