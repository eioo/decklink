import type { ArtworkCategory } from "../../types/artwork";

export const categoryAspect: Record<ArtworkCategory, string> = {
  portrait: "aspect-[2/3]",
  landscape: "aspect-[92/43]",
  hero: "aspect-[1920/620]",
  logo: "aspect-[10/3]",
  icon: "aspect-square",
};

export const categoryGrid: Record<ArtworkCategory, string> = {
  portrait: "grid-cols-[repeat(auto-fill,minmax(104px,1fr))]",
  landscape: "grid-cols-[repeat(auto-fill,minmax(190px,1fr))]",
  hero: "grid-cols-[repeat(auto-fill,minmax(220px,1fr))]",
  logo: "grid-cols-[repeat(auto-fill,minmax(180px,1fr))]",
  icon: "grid-cols-[repeat(auto-fill,minmax(84px,1fr))]",
};

export const categoryObjectFit: Record<ArtworkCategory, string> = {
  portrait: "object-cover",
  landscape: "object-cover",
  hero: "object-cover",
  logo: "object-contain",
  icon: "object-cover",
};

export function releaseYear(releaseDate: number | null): number | null {
  if (!releaseDate) {
    return null;
  }
  const milliseconds =
    releaseDate > 10_000_000_000 ? releaseDate : releaseDate * 1000;
  const date = new Date(milliseconds);
  const year = date.getUTCFullYear();
  return year >= 1900 && year <= 2200 ? year : null;
}
