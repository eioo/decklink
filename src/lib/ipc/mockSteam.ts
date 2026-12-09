import type { CompatibilityTool, SteamOverview } from "../../types/steam";

export const mockCompatibilityTools: CompatibilityTool[] = [
  { id: "proton_experimental", label: "Proton Experimental" },
  { id: "proton_hotfix", label: "Proton Hotfix" },
  { id: "proton_9", label: "Proton 9.0" },
  { id: "proton_8", label: "Proton 8.0" },
];

export const mockSteamOverview: SteamOverview = {
  installations: [
    {
      id: "/home/deck/.local/share/Steam",
      path: "/home/deck/.local/share/Steam",
      flavor: "native",
      accounts: [
        {
          id: "preview",
          label: "Preview Player",
          shortcutCount: 12,
          readError: null,
        },
      ],
    },
  ],
  selected: null,
  warnings: ["Preview Steam data: no Steam files were read."],
};
