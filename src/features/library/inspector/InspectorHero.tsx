import { Icon } from "../../../components/Icon";
import { fallbackToneIndex, fallbackTones } from "../../../lib/coverFallback";
import type { CandidateArtwork } from "../../../types/artwork";
import type { Candidate } from "../../../types/library";

export function InspectorHero({
  candidate,
  artwork,
}: {
  candidate: Candidate;
  artwork: CandidateArtwork | null;
}) {
  const asset =
    artwork?.choices.find((choice) => choice.category === "hero")?.asset ??
    artwork?.choices.find((choice) => choice.category === "landscape")?.asset ??
    artwork?.choices.find((choice) => choice.category === "portrait")?.asset ??
    null;
  const tone = fallbackTones[fallbackToneIndex(candidate.title)];

  return (
    <div
      className={`relative h-36 overflow-hidden rounded-lg border border-line ${tone}`}
    >
      {asset ? (
        <img
          src={asset.url}
          alt=""
          loading="lazy"
          decoding="async"
          className="absolute inset-0 size-full object-cover"
        />
      ) : (
        <div
          aria-hidden="true"
          className="absolute inset-0 flex items-center justify-center text-fg/10"
        >
          <svg
            viewBox="0 0 100 100"
            preserveAspectRatio="xMidYMid slice"
            className="absolute inset-0 size-full"
          >
            <circle cx="84" cy="18" r="34" fill="currentColor" />
            <circle cx="16" cy="92" r="28" fill="currentColor" opacity=".55" />
            <path
              d="M-10 72 72 -10M12 112 112 12"
              stroke="currentColor"
              strokeWidth="1"
              opacity=".7"
            />
          </svg>
          <Icon
            name="controller"
            className="relative size-10 text-fg/30"
            strokeWidth={1.4}
          />
        </div>
      )}
      <div className="absolute inset-x-0 bottom-0 h-12 bg-sunken/45" />
    </div>
  );
}
