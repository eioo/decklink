import type { ComponentProps } from "react";
import { useScanRoots } from "../discovery/useScanRoots";
import { LibraryScreen as LibraryScreenView } from "./LibraryScreen";

type TestLibraryScreenProps = Omit<
  ComponentProps<typeof LibraryScreenView>,
  "scanRoots"
>;

export function LibraryScreen(props: TestLibraryScreenProps) {
  const scanRoots = useScanRoots(props.api);
  return <LibraryScreenView {...props} scanRoots={scanRoots} />;
}
