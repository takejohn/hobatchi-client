// @ts-check

import { readFile } from 'node:fs/promises';

const version = process.argv[2];

if (version == null) {
    throw new Error('One positional argument is required for version');
}

const changelog = await readFile('CHANGELOG.md', 'utf8');

const headings = [...changelog.matchAll(/^## \[([^\]]+)\](?:\s+-\s+.*)?$/gm)];

const target = headings.find((heading) => heading[1] === version);
if (!target) {
    throw new Error(`Version ${version} not found in CHANGELOG.md`);
}

const start = target.index + target[0].length;

const nextHeading = headings.find((heading) => heading.index > target.index);
const notes = changelog.slice(start, nextHeading?.index).trim();
if (notes === '') {
    throw new Error(`Release notes for ${version} are empty`);
}

console.log(notes);
