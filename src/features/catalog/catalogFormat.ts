import type { SteamCatalogStatus } from "../../types/steam";

const byteFormatter = new Intl.NumberFormat(undefined, {
  maximumFractionDigits: 1,
});

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return "0 MB";
  }
  if (bytes < 1024 * 1024) {
    return `${byteFormatter.format(bytes / 1024)} KB`;
  }
  return `${byteFormatter.format(bytes / (1024 * 1024))} MB`;
}

export function catalogPhaseLabel(phase: SteamCatalogStatus["phase"]): string {
  switch (phase) {
    case "loading":
      return "Reading the cached catalog";
    case "checking":
      return "Checking for catalog updates";
    case "downloading":
      return "Downloading Steam catalog";
    case "preparing":
      return "Preparing the local title index";
    case "ready":
      return "Steam catalog ready";
    case "error":
      return "Catalog update failed";
    case "idle":
      return "Waiting for the catalog";
  }
}
