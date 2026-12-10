import type {
  ArtworkAsset,
  ArtworkCategory,
  ArtworkGame,
  CandidateArtwork,
} from "../../types/artwork";

export const mockArtworkGames: ArtworkGame[] = [
  {
    id: 2254,
    name: "Aster",
    releaseDate: 1600000000,
    types: ["steam"],
    verified: true,
  },
  {
    id: 21207,
    name: "Aster II",
    releaseDate: 1710000000,
    types: ["steam"],
    verified: true,
  },
  {
    id: 12020,
    name: "Lanternfall",
    releaseDate: 1516000000,
    types: ["steam"],
    verified: true,
  },
  {
    id: 14593,
    name: "Velvet Comet",
    releaseDate: 1498000000,
    types: ["steam"],
    verified: true,
  },
  {
    id: 413150,
    name: "Juniper Harbor",
    releaseDate: 1451600000,
    types: ["steam"],
    verified: true,
  },
  {
    id: 632470,
    name: "Signal Atelier",
    releaseDate: 1571000000,
    types: ["steam"],
    verified: true,
  },
];

const categoryShape: Record<
  ArtworkCategory,
  { width: number; height: number; label: string }
> = {
  portrait: { width: 600, height: 900, label: "Portrait" },
  landscape: { width: 920, height: 430, label: "Wide" },
  hero: { width: 1920, height: 620, label: "Hero" },
  logo: { width: 1000, height: 300, label: "Logo" },
  icon: { width: 512, height: 512, label: "Icon" },
};

const styles = ["alternate", "material", "official"];

function escapeXml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function mockImageUrl(
  game: ArtworkGame,
  category: ArtworkCategory,
  index: number,
): string {
  const shape = categoryShape[category];
  const title = escapeXml(game.name);
  const label = escapeXml(`${shape.label} preview ${index + 1}`);
  const titleSize = Math.round(shape.width / 10);
  const labelSize = Math.round(shape.width / 24);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${shape.width}" height="${shape.height}" viewBox="0 0 ${shape.width} ${shape.height}"><rect width="100%" height="100%" fill="#2C323B"/><rect x="12" y="12" width="${shape.width - 24}" height="${shape.height - 24}" rx="6" fill="none" stroke="#4B535F"/><text x="50%" y="46%" fill="#EFF0F1" font-family="system-ui, sans-serif" font-size="${titleSize}" font-weight="600" text-anchor="middle" dominant-baseline="middle">${title}</text><text x="50%" y="56%" fill="#9BA6B3" font-family="system-ui, sans-serif" font-size="${labelSize}" text-anchor="middle" dominant-baseline="middle">${label}</text></svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

export function mockArtworkAssets(
  gameId: number,
  category: ArtworkCategory,
): ArtworkAsset[] {
  const game =
    mockArtworkGames.find((value) => value.id === gameId) ??
    mockArtworkGames[0];
  const shape = categoryShape[category];

  return Array.from({ length: 3 }, (_, index) => {
    const url = mockImageUrl(game, category, index);
    return {
      id: game.id * 10 + index + 1,
      score: 30 - index * 10,
      style: styles[index] ?? "alternate",
      width: shape.width,
      height: shape.height,
      mime: "image/svg+xml",
      url,
      thumbUrl: url,
      author: index === 0 ? "DeckLink preview" : `Fixture artist ${index + 1}`,
    };
  });
}

function previewAppId(title: string): number {
  let hash = 0;
  for (const character of title) {
    hash = (hash * 31 + character.charCodeAt(0)) % 900_000;
  }
  return hash + 100_000;
}

export function mockOfficialArtwork(
  candidateId: string,
  title: string,
  appId = previewAppId(title),
): CandidateArtwork {
  const game: ArtworkGame = {
    id: appId,
    name: title,
    releaseDate: null,
    types: ["steam-store"],
    verified: true,
  };
  const categories: ArtworkCategory[] = [
    "portrait",
    "landscape",
    "hero",
    "logo",
    "icon",
  ];

  return {
    candidateId,
    provider: "steam-store",
    game,
    choices: categories.map((category, index) => {
      const shape = categoryShape[category];
      const url = mockImageUrl(game, category, 0);
      return {
        category,
        asset: {
          id: game.id * 10 + index + 1,
          score: 100,
          style: "official",
          width: shape.width,
          height: shape.height,
          mime: "image/svg+xml",
          url,
          thumbUrl: url,
          author: "DeckLink preview",
        },
      };
    }),
  };
}
