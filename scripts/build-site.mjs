import { mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";

const root = process.cwd();
const sourcePath = path.join(root, "main file");
const outDir = path.join(root, "site");
const outPath = path.join(outDir, "main-file.txt");

await mkdir(outDir, { recursive: true });

const buf = await readFile(sourcePath);
await writeFile(outPath, buf);

process.stdout.write(`Wrote ${outPath}\n`);

