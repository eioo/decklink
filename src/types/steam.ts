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
