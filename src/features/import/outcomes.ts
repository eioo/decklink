export type ImportOutcome =
  | { state: "importing" }
  | { state: "added"; appId: number; warnings: string[] }
  | { state: "addedWithWarnings"; appId: number; warnings: string[] }
  | { state: "failed"; message: string }
  | { state: "artworkUpdating" }
  | { state: "artworkUpdated"; appId: number; warnings: string[] }
  | { state: "artworkFailed"; message: string };
