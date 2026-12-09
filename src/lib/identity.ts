/**
 * One duplicate-identity policy mirrored from the Rust `steam::identity`
 * module. It must stay in step with `src-tauri/src/steam/identity.rs`; the
 * shared table in `src/test/fixtures/identity-keys.json` proves that.
 */

function unquoteExecutable(value: string): string {
  return value.length >= 2 && value.startsWith('"') && value.endsWith('"')
    ? value.slice(1, -1)
    : value;
}

/** The shared comparison key for an executable path. */
export function executableKey(value: string): string {
  return unquoteExecutable(value.trim())
    .trim()
    .replace(/\\/g, "/")
    .toLowerCase();
}

/** The shared comparison key for a display title. */
export function titleKey(value: string): string {
  return value.trim().toLowerCase();
}
