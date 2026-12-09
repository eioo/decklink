import { invoke, isTauri } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type { AppInfo, CandidateEdit, LibrarySnapshot } from "../../types/library";
import type { ScanJob, ScanRoot } from "../../types/discovery";
import type { SteamOverview } from "../../types/steam";
import type { DeckLinkApi } from "./contract";
import { createMockApi } from "./mock";

const mockApi = createMockApi();

/**
 * Read-only desktop bridge. The browser preview uses mock data; the desktop
 * shell validates folders and discovers executables in Rust.
 */
export const api: DeckLinkApi = {
  async getAppInfo(): Promise<AppInfo> {
    if (!isTauri()) {
      return mockApi.getAppInfo();
    }
    return invoke<AppInfo>("get_app_info");
  },

  async listLibrary(): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return mockApi.listLibrary();
    }
    return invoke<LibrarySnapshot>("list_library");
  },

  async listSteamTargets(): Promise<SteamOverview> {
    if (!isTauri()) {
      return mockApi.listSteamTargets();
    }
    return invoke<SteamOverview>("list_steam_targets");
  },

  async chooseScanFolder(): Promise<string | null> {
    if (!isTauri()) {
      return mockApi.chooseScanFolder();
    }

    const selected = await open({
      directory: true,
      multiple: false,
      title: "Choose a games folder",
    });
    return typeof selected === "string" ? selected : null;
  },

  async chooseExecutable(): Promise<string | null> {
    if (!isTauri()) {
      return mockApi.chooseExecutable();
    }

    const selected = await open({
      directory: false,
      multiple: false,
      title: "Choose an executable",
    });
    return typeof selected === "string" ? selected : null;
  },

  async listScanRoots(): Promise<ScanRoot[]> {
    if (!isTauri()) {
      return mockApi.listScanRoots();
    }
    return invoke<ScanRoot[]>("list_scan_roots");
  },

  async addScanRoot(path: string): Promise<ScanRoot[]> {
    if (!isTauri()) {
      return mockApi.addScanRoot(path);
    }
    return invoke<ScanRoot[]>("add_scan_root", { path });
  },

  async removeScanRoot(id: string): Promise<ScanRoot[]> {
    if (!isTauri()) {
      return mockApi.removeScanRoot(id);
    }
    return invoke<ScanRoot[]>("remove_scan_root", { id });
  },

  async startScan(rootIds?: string[]): Promise<ScanJob> {
    if (!isTauri()) {
      return mockApi.startScan(rootIds);
    }
    return invoke<ScanJob>("start_scan", { rootIds: rootIds ?? null });
  },

  async getScanStatus(jobId: string): Promise<ScanJob> {
    if (!isTauri()) {
      return mockApi.getScanStatus(jobId);
    }
    return invoke<ScanJob>("get_scan_status", { jobId });
  },

  async cancelScan(jobId: string): Promise<void> {
    if (!isTauri()) {
      return mockApi.cancelScan(jobId);
    }
    return invoke<void>("cancel_scan", { jobId });
  },

  async addManualExecutable(path: string): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return mockApi.addManualExecutable(path);
    }
    return invoke<LibrarySnapshot>("add_manual_executable", { path });
  },

  async updateCandidate(edit: CandidateEdit): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return mockApi.updateCandidate(edit);
    }
    return invoke<LibrarySnapshot>("update_candidate", { edit });
  },

  async removeManualCandidate(id: string): Promise<LibrarySnapshot> {
    if (!isTauri()) {
      return mockApi.removeManualCandidate(id);
    }
    return invoke<LibrarySnapshot>("remove_manual_candidate", { id });
  },
};
