import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { SteamLiveStatus } from "../types/steam";
import { BrandLogo } from "./BrandLogo";
import { Button } from "./Button";
import { Icon } from "./Icon";

type SteamConnectionStatusProps = {
  status: SteamLiveStatus | null;
  loading: boolean;
  error: string | null;
};

type ConnectionMeta = {
  label: string;
  detail: string | null;
  tone: string;
};

function connectionMeta({
  status,
  loading,
  error,
}: SteamConnectionStatusProps): ConnectionMeta {
  if (error) {
    return {
      label: "Steam status unavailable",
      detail: null,
      tone: "text-danger",
    };
  }
  if (loading && !status) {
    return { label: "Checking Steam", detail: null, tone: "text-fg-faint" };
  }
  if (!status) {
    return { label: "Steam not connected", detail: null, tone: "text-fg-faint" };
  }

  switch (status.mode) {
    case "live":
      return {
        label: "Steam connected",
        detail: "Live integration",
        tone: "text-success",
      };
    case "runningDisconnected":
      return {
        label: "Steam running",
        detail: "Debugging unavailable",
        tone: "text-warning",
      };
    case "offline":
      return {
        label: status.steamRunning ? "Steam running" : "Steam closed",
        detail: status.steamRunning ? "Offline only" : "Offline imports available",
        tone: "text-fg-muted",
      };
    case "incompatible":
      return {
        label: "Steam unsupported",
        detail: status.steamRunning ? "Live APIs unavailable" : null,
        tone: "text-warning",
      };
  }
}

export function SteamConnectionStatus(props: SteamConnectionStatusProps) {
  const meta = connectionMeta(props);
  const title = props.status?.warnings.length
    ? props.status.warnings.join(" · ")
    : props.status?.message ?? meta.label;

  return (
    <span
      role="status"
      title={title}
      className="flex min-w-0 items-center gap-2.5 text-[13px] text-fg-muted"
    >
      <span
        aria-hidden="true"
        className={`size-2 shrink-0 rounded-full bg-current ${meta.tone}`}
      />
      <span className={`truncate font-medium ${meta.tone}`}>{meta.label}</span>
      {meta.detail ? (
        <span className="hidden truncate text-fg-faint sm:inline">
          {meta.detail}
        </span>
      ) : null}
    </span>
  );
}

async function closeWindow() {
  if (isTauri()) {
    await getCurrentWindow().close();
    return;
  }
  window.close();
}

export function AppHeader(props: SteamConnectionStatusProps) {
  return (
    <header className="flex h-14 shrink-0 items-center justify-between gap-4 border-b border-line bg-surface pl-0 pr-5 2xl:h-16">
      <div
        data-tauri-drag-region
        className="flex min-w-0 flex-1 items-center self-stretch"
      >
        <BrandLogo className="pl-4" />
      </div>
      <div className="flex min-w-0 items-center gap-3">
        <SteamConnectionStatus {...props} />
        <Button
          variant="ghost"
          iconOnly
          aria-label="Close DeckLink"
          title="Close DeckLink"
          onClick={() => void closeWindow()}
          className="text-fg-faint hover:bg-danger/15 hover:text-danger"
        >
          <Icon name="close" className="size-5" />
        </Button>
      </div>
    </header>
  );
}
