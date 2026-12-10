import {
  Check,
  ChevronDown,
  ChevronRight,
  Copy,
  Ellipsis,
  FilePlus2,
  Folder,
  Gamepad2,
  Grid2X2,
  HardDrive,
  Image,
  LayoutGrid,
  Link2,
  List,
  Minus,
  Pencil,
  Plus,
  RefreshCw,
  Search,
  Settings,
  ShieldCheck,
  Square,
  Trash2,
  TriangleAlert,
  X,
  type LucideIcon,
} from "lucide-react";

export type IconName =
  | "library"
  | "settings"
  | "folder"
  | "file-plus"
  | "refresh"
  | "search"
  | "grid"
  | "list"
  | "pencil"
  | "check"
  | "close"
  | "minimize"
  | "maximize"
  | "restore-window"
  | "shield"
  | "link"
  | "controller"
  | "warning"
  | "hard-drive"
  | "trash"
  | "chevron-down"
  | "chevron-right"
  | "plus"
  | "more"
  | "image";

const icons: Record<IconName, LucideIcon> = {
  library: LayoutGrid,
  settings: Settings,
  folder: Folder,
  "file-plus": FilePlus2,
  refresh: RefreshCw,
  search: Search,
  grid: Grid2X2,
  list: List,
  pencil: Pencil,
  check: Check,
  close: X,
  minimize: Minus,
  maximize: Square,
  "restore-window": Copy,
  shield: ShieldCheck,
  link: Link2,
  controller: Gamepad2,
  warning: TriangleAlert,
  "hard-drive": HardDrive,
  trash: Trash2,
  "chevron-down": ChevronDown,
  "chevron-right": ChevronRight,
  plus: Plus,
  more: Ellipsis,
  image: Image,
};

type IconProps = {
  name: IconName;
  className?: string;
  strokeWidth?: number;
};

export function Icon({
  name,
  className = "size-5",
  strokeWidth = 1.8,
}: IconProps) {
  const Glyph = icons[name];
  return (
    <Glyph
      aria-hidden="true"
      className={className}
      strokeWidth={strokeWidth}
      absoluteStrokeWidth
    />
  );
}
