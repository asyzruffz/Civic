// Run node Assets/3D/skins/render.mjs to build the runtime atlases with Inkscape.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { face } from './faces.mjs';
import { outfit } from './outfits.mjs';
import { faces, jobs, residents } from './roster.mjs';
import { at, box, ink, ivory, line, mix, path } from './vector.mjs';

const windows = 'C:/Program Files/Inkscape/bin/inkscape.com';
const inkscape = process.env.INKSCAPE || (existsSync(windows) ? windows : 'inkscape');
const vector = process.argv.includes('--svg');

function legs(style, trousers, trim) {
    const dark = mix(trousers, ink, 0.29);
    const light = mix(trousers, ivory, 0.16);
    let art = box(trousers, 614, 764, 410, 260) + box(dark, 614, 783, 410, 22);
    for (const x of [671, 783, 861, 973]) {
        art += box(dark, x - 20, 909, 40, 34, 7) + line(light, 3, `M${x - 12} 916 h23`);
        art += box(light, x - 6, 778, 12, 31, 2);
    }
    art += box(dark, 614, 979, 410, 45);
    if (['firefighter', 'paramedic', 'safety', 'engineer'].includes(style)) {
        art += box(trim, 614, 951, 410, 24) + box(ivory, 614, 958, 410, 9);
    }
    return art;
}

function shoes(upper, trim) {
    const sole = mix(upper, ink, 0.7);
    let art = box(sole, 640, 0, 384, 135) + box(sole, 640, 128, 183, 396);
    for (const y of [150, 325]) {
        art += at(0, y, 1, path(upper, 'M663 -2 H803 L795 52 L757 140 Q730 160 697 140 L672 68Z') +
            path(trim, 'M688 -3 H773 L756 46 Q728 72 700 46Z') +
            path(trim, 'M689 111 Q729 86 768 111 L754 139 Q729 161 699 139Z') +
            line(ivory, 5, 'M716 64 H741 M716 75 H741 M716 86 H741'));
    }
    return art;
}

function texture(style, person, color, trim, trousers, cuff) {
    const portrait = faces[person];
    const skin = portrait[0];
    return `<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024">
<g stroke-linecap="round" stroke-linejoin="round">
${box(skin, 0, 0, 1024, 1024)}
${face(portrait, trim)}
${outfit(style, skin, color, trim, cuff)}
${legs(style, trousers, trim)}
${shoes(mix(color, ink, 0.42), trim)}
</g></svg>`;
}

function render(group, id, ...design) {
    const dir = new URL('../characters/textures/' + group + '/', import.meta.url);
    mkdirSync(dir, { recursive: true });
    const dest = fileURLToPath(new URL(id + (vector ? '.svg' : '.png'), dir));
    const svg = texture(...design);
    if (vector) return writeFileSync(dest, svg);
    const result = spawnSync(inkscape, ['--pipe', '--export-area-page', '--export-png-color-mode=RGB_8',
        '--export-filename=' + dest], { input: svg, encoding: 'utf8' });
    if (result.error || result.status !== 0 || !existsSync(dest)) throw result.error || new Error(result.stderr);
}

for (const [id, person, ...uniform] of jobs) {
    render('professions', id, id, person, ...uniform);
    render('player', id, id, 'player', ...uniform);
}
for (const [name, ...design] of residents) render('residents', name, ...design);
