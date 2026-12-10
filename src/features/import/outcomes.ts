export type ImportOutcome =
  | { state: "importing" }
  | { state: "added"; appId: number; warnings: string[] }
  | { state: "addedWithWarnings"; appId: number; warnings: string[] }
  | { state: "failed"; message: string }
  | { state: "updating"; fields: boolean }
  | { state: "updated"; appId: number; warnings: string[] }
  | { state: "updatedWithWarnings"; appId: number; warnings: string[] }
  | { state: "updateFailed"; message: string }
  | { state: "artworkUpdating" }
  | { state: "artworkUpdated"; appId: number; warnings: string[] }
  | { state: "artworkFailed"; message: string };
