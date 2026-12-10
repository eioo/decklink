import brandSymbol from "../../assets/symbols/orbit-dark.svg";

export function BrandLogo({ className = "" }: { className?: string }) {
  return (
    <span
      className={`flex select-none items-center gap-3 ${className}`}
    >
      <img
        src={brandSymbol}
        alt=""
        aria-hidden="true"
        className="size-6 shrink-0"
        draggable={false}
      />
      <span className="text-xl font-semibold tracking-tight text-fg">
        DeckLink
      </span>
    </span>
  );
}
