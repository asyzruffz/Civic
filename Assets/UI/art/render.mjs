// Original Civic gameplay artwork. Run node Assets/UI/art/render.mjs with Inkscape 1.4.
// Pass --svg to export editable vector masters beside the PNGs instead.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname } from 'node:path';
import { dialogue } from './dialogue.mjs';
import { systems } from './systems.mjs';
import { icons } from './icons.mjs';
import { inventory } from './inventory.mjs';

const windows = 'C:/Program Files/Inkscape/bin/inkscape.com';
const inkscape = process.env.INKSCAPE || (existsSync(windows) ? windows : 'inkscape');
const vector = process.argv.includes('--svg');

function gradient(id, colors, x = 0) {
    const stops = colors.map((color, i) =>
        `<stop offset="${i / (colors.length - 1)}" stop-color="${color}"/>`);
    return `<linearGradient id="${id}" x2="${x}" y2="1">${stops.join('')}</linearGradient>`;
}

const defs = [
    gradient('rim', ['#ffffff', '#f9f3ea', '#e1d6c6', '#b6a794'], 0.23),
    gradient('face', ['#fffdf8', '#f5efe5', '#e2d7c7'], 0.52),
    gradient('well', ['#b6a691', '#ede5d9', '#ffffff'], 0.15),
    gradient('paper', ['#e8dfd2', '#f5efe5', '#f3ede3', '#efe8dd', '#fcf8f0']),
    gradient('teal', ['#249182', '#0e625f', '#094b49'], 0.28),
    gradient('sea', ['#87d5bc', '#289786', '#0e625f']),
    gradient('ink', ['#162e2b', '#20352f', '#37554b']),
    ...[0.8, 1.8, 3, 5, 8].map(r =>
        `<filter id="b${r}" x="-70%" y="-70%" width="240%" height="240%"><feGaussianBlur stdDeviation="${r}"/></filter>`),
].join('\n');

function draw(name, w, h, body) {
    const file = fileURLToPath(new URL('../gameplay/' + name + (vector ? '.svg' : '.png'), import.meta.url));
    mkdirSync(dirname(file), { recursive: true });
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">
<defs>${defs}</defs>
<g stroke-linejoin="round" stroke-linecap="round">${body}</g>
</svg>`;
    if (vector) return writeFileSync(file, svg);
    const result = spawnSync(inkscape, ['--pipe', '--export-area-page', '--export-dpi=192',
        '--export-filename=' + file], { input: svg, encoding: 'utf8' });
    if (result.error || result.status !== 0) throw result.error || new Error(result.stderr);
}

if (!process.argv.includes('--inventory')) {
    dialogue(draw);
    systems(draw);
    icons(draw);
}
inventory(draw);
