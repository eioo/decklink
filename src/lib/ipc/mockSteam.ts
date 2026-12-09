import type { SteamOverview } from "../../types/steam";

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
  warnings: ["Preview Steam data: no Steam files were read."],
};
