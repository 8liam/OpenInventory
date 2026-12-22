/** Finds the Tailwind class strings the components pass to `cn`, read from their source. */
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { cn } from "../../src/utils/cn.ts";

const SOURCE_FILE = /\.tsx?$/;
const TEST_FILE = /\.test\.tsx?$/;
const COMMENT = /\/\*[\s\S]*?\*\/|^\s*\/\/.*$/gm;
/** Quoted strings and the literal chunks of a template string. */
const STRING = /"((?:[^"\\\n]|\\.)*)"|'((?:[^'\\\n]|\\.)*)'|`([^`]*)`/g;
const TEMPLATE_HOLE = /\$\{[^}]*\}/;
const CLASS_TOKEN = /^[a-z@!*[-][^"'<>{}]*$/;
const CLASS_NAME_PROP = /[cC]lassName=(?:"([^"]*)"|\{[^}]*?"([^"]*)"[^}]*\})/g;

export type FolderClasses = { readonly folder: string; readonly classes: readonly string[] };

function sourceFiles(directory: string): string[] {
  return readdirSync(directory)
    .sort()
    .flatMap((name) => {
      const path = join(directory, name);
      if (statSync(path).isDirectory()) return sourceFiles(path);
      return SOURCE_FILE.test(name) && !TEST_FILE.test(name) ? [path] : [];
    });
}

/** tailwind-merge drops the first of two equal classes only when it knows the class. */
export function isKnownClass(token: string): boolean {
  return cn(`${token} ${token}`) === token;
}

function isClassString(text: string): boolean {
  const tokens = text.split(/\s+/).filter(Boolean);
  if (tokens.length === 0 || !tokens.every((token) => CLASS_TOKEN.test(token))) return false;
  return tokens.filter(isKnownClass).length * 2 >= tokens.length;
}

function classStrings(source: string): string[] {
  const found: string[] = [];
  for (const match of source.replace(COMMENT, "").matchAll(STRING)) {
    const text = match[1] ?? match[2] ?? match[3] ?? "";
    found.push(...text.split(TEMPLATE_HOLE).map((part) => part.trim()));
  }
  return found.filter(isClassString);
}

/** Class strings by component folder; loose files such as routes count as one folder each. */
export function classesByFolder(root: string): FolderClasses[] {
  return readdirSync(root)
    .sort()
    .map((name) => {
      const path = join(root, name);
      const files = statSync(path).isDirectory() ? sourceFiles(path) : [path];
      const classes = files.flatMap((file) => classStrings(readFileSync(file, "utf8")));
      return { folder: name, classes: [...new Set(classes)] };
    })
    .filter(({ classes }) => classes.length > 0);
}

/** Strings one component hands another as `className`, which is what overrides a base. */
export function overrideClasses(root: string): string[] {
  const found = sourceFiles(root).flatMap((file) =>
    [...readFileSync(file, "utf8").matchAll(CLASS_NAME_PROP)].map((m) => m[1] ?? m[2] ?? ""),
  );
  return [...new Set(found)].filter(isClassString);
}
