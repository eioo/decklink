export const fallbackTones = [
  "bg-cover-1",
  "bg-cover-2",
  "bg-cover-3",
  "bg-cover-4",
  "bg-cover-5",
  "bg-cover-6",
] as const;

/** Stable per-title tone selection; no title ever has a random cover colour. */
export function fallbackToneIndex(title: string): number {
  let hash = 5381;
  for (const character of title) {
    hash = (hash * 33 + character.codePointAt(0)!) % 2_147_483_647;
  }
  return hash % fallbackTones.length;
}
