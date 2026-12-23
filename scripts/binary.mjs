import { createHash } from "node:crypto";
import { join } from "node:path";
import { writeFileSync } from "node:fs";

// the standalone checker publishes its binaries from zacesshq/contrast with the same names
export async function releaseBinary(
  name,
  tag,
  folder,
  request = fetch,
  repository = "zacesshq/checks",
) {
  if (!/^v\d+\.\d+\.\d+$/.test(tag)) throw Error("Expected a version tag");
  if (!/^zacesshq\/[a-z-]+$/.test(repository))
    throw Error("Expected a Zacess repository");
  const base =
    "https://github.com/" + repository + "/releases/download/" + tag + "/";
  const asset = name + "-linux-x64";
  async function download(filename) {
    const response = await request(base + filename, {
      signal: AbortSignal.timeout(60000),
    });
    if (!response.ok)
      throw Error("Cannot download " + filename + " for " + tag);
    return response;
  }
  const list = await (await download("SHA256SUMS")).text();
  const bytes = Buffer.from(await (await download(asset)).arrayBuffer());
  const digest = createHash("sha256").update(bytes).digest("hex");
  if (!list.split(/\r?\n/).includes(digest + "  " + asset))
    throw Error("Checksum mismatch for " + asset);
  const file = join(folder, asset);
  writeFileSync(file, bytes, { flag: "wx", mode: 0o700 });
  return file;
}
