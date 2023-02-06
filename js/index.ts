/**
 * Thin typed wrapper over the wasm-bindgen output
 * (2023-02). Kept by hand for now; when a project
 * adopts seam-gen, this file is replaced by the
 * generated one (the diff is small: the shapes
 * match by convention).
 */
import init, {
  process as rustProcess,
  version as rustVersion,
} from "../pkg/my_wasm_module";

let ready: Promise<void> | null = null;

/** Load the module once. */
export function load(): Promise<void> {
  if (!ready) ready = init();
  return ready;
}

/** Run the module's transform; the bytes come
 *  back as a fresh Uint8Array (owned). */
export async function process(
  data: Uint8Array
): Promise<Uint8Array> {
  await load();
  return rustProcess(data);
}

/** The version string; useful in logs to catch a
 *  stale .wasm next to a fresh .js. */
export async function version(): Promise<string> {
  await load();
  return rustVersion();
}
