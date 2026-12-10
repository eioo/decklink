import { useState } from "react";
import { Icon } from "./Icon";
import { fallbackToneIndex, fallbackTones } from "../lib/coverFallback";
import type { Candidate } from "../types/library";
import type { CandidateArtwork } from "../types/artwork";

type GameCoverProps = {
  candidate: Candidate;
  artwork?: CandidateArtwork | null;
  compact?: boolean;
  allowOtherArtwork?: boolean;
  className?: string;
  loading?: boolean;
};

function FallbackCover({
  title,
  compact,
  loading,
  unavailable,
}: {
  title: string;
  compact: boolean;
  loading: boolean;
  unavailable: boolean;
}) {
  const tone = fallbackTones[fallbackToneIndex(title)];

  return (
    <div
      data-cover-state={loading ? "loading" : "missing"}
      className={`absolute inset-0 flex items-center justify-center overflow-hidden text-center ${
        loading ? "bg-surface" : tone
      } ${unavailable ? "opacity-55" : ""}`}
    >
      {loading ? (
        <span className="size-8 rounded-full border border-line bg-raised motion-safe:animate-pulse" />
      ) : (
        <>
          <svg
            aria-hidden="true"
            viewBox="0 0 100 100"
            preserveAspectRatio="xMidYMid slice"
            className="absolute inset-0 size-full text-fg/10"
          >
            <circle cx="84" cy="16" r="30" fill="currentColor" />
            <circle cx="12" cy="92" r="26" fill="currentColor" opacity=".55" />
            <path
              d="M-12 68 68 -12M8 112 112 8"
              stroke="currentColor"
              strokeWidth="1"
              opacity=".7"
            />
          </svg>
          {compact ? null : (
            <span className="relative z-10 flex max-h-full flex-col items-center gap-3 px-4">
              <Icon
                name="controller"
                className="size-8 text-fg/55"
                strokeWidth={1.5}
              />
              <span className="line-clamp-4 text-balance text-[15px] font-semibold leading-snug text-fg/90 [overflow-wrap:anywhere]">
                {title}
              </span>
              <span className="text-[8px] font-semibold text-fg/45">DECKLINK</span>
            </span>
          )}
        </>
      )}
    </div>
  );
}

export function GameCover({
  candidate,
  artwork = null,
  compact = false,
  allowOtherArtwork = false,
  className = "",
  loading = false,
}: GameCoverProps) {
  const unavailable = candidate.status === "unavailable";
  const portrait = artwork?.choices.find(
    (choice) => choice.category === "portrait",
  )?.asset;
  const asset = portrait ?? (allowOtherArtwork ? artwork?.choices[0]?.asset : undefined);
  const imageUrl = asset ? (compact ? asset.thumbUrl : asset.url) : null;
  const [failedUrl, setFailedUrl] = useState<string | null>(null);
  const showImage = imageUrl !== null && failedUrl !== imageUrl;

  return (
    <div
      aria-hidden="true"
      className={`relative aspect-[2/3] w-full overflow-hidden bg-sunken ${className}`}
    >
      {showImage ? (
        <img
          src={imageUrl ?? undefined}
          alt=""
          loading="lazy"
          decoding="async"
          onError={() => setFailedUrl(imageUrl)}
          className={`absolute inset-0 size-full ${portrait ? "object-cover" : "object-contain"} ${
            unavailable ? "opacity-55" : ""
          }`}
        />
      ) : (
        <FallbackCover
          title={candidate.title}
          compact={compact}
          loading={loading && !artwork}
          unavailable={unavailable}
        />
      )}

      {compact ? null : (
        <div className="pointer-events-none absolute inset-x-0 bottom-0 h-10 bg-sunken/35" />
      )}
    </div>
  );
}
