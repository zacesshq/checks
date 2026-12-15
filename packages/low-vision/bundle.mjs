import { writeFile } from "node:fs/promises";
import { prepare } from "./dist/browser.js";

// both runners inject the same closure without exposing document content to a server
await writeFile(
  new URL("../pytest-zacess/src/pytest_zacess/browser.js", import.meta.url),
  "(" + prepare.toString() + ")()\n",
);
