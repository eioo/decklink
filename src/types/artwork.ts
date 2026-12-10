import type { SteamCandidate } from "./steam";

export type ArtworkCategory =
  | "portrait"
  | "landscape"
  | "hero"
  | "logo"
  | "icon";

export const artworkCategories: readonly ArtworkCategory[] = [
  "portrait",
  "landscape",
  "hero",
  "logo",
  "icon",
];

export const artworkCategoryLabels: Record<ArtworkCategory, string> = {
  portrait: "Portrait",
  landscape: "Wide",
  hero: "Hero",
  logo: "Logo",
  icon: "Icon",
};

export type ArtworkProvider = "steamgriddb" | "steam-store";

export type OfficialArtworkSource = "steam" | "steamgriddb";

export type ArtworkPreferences = {
  officialSource: OfficialArtworkSource;
};

export type ArtworkGame = {
  id: number;
  name: string;
  releaseDate: number | null;
  types: string[];
  verified: boolean;
};

export type ArtworkAsset = {
  id: number;
  score: number;
  style: string;
  width: number;
  height: number;
  mime: string;
  url: string;
  thumbUrl: string;
  author: string | null;
};

export type ArtworkChoice = {
  category: ArtworkCategory;
  asset: ArtworkAsset;
};

export type CandidateArtwork = {
  candidateId: string;
  provider?: ArtworkProvider;
  game: ArtworkGame;
  choices: ArtworkChoice[];
};

export type ArtworkKeyStorage = "keyring" | "file" | "session";

export type ArtworkKeyStatus = {
  configured: boolean;
  storage: ArtworkKeyStorage;
};

export type OfficialArtworkOutcome =
  | { kind: "applied"; artworks: CandidateArtwork[] }
  | { kind: "needsMatch"; candidates: SteamCandidate[]; error?: string };
