// Coordinates are in the 1024 × 1024 character-medium UV atlas.
export const ink = '211c30', ivory = 'fff5df', gold = 'ffc54c';

export function mix(a, b, amount) {
    return [0, 2, 4].map(i => {
        const x = parseInt(a.slice(i, i + 2), 16);
        const y = parseInt(b.slice(i, i + 2), 16);
        return Math.round(x + (y - x) * amount).toString(16).padStart(2, '0');
    }).join('');
}

export const path = (color, d) => `<path fill="#${color}" d="${d}"/>`;
export const line = (color, width, d) =>
    `<path fill="none" stroke="#${color}" stroke-width="${width}" d="${d}"/>`;
export const box = (color, x, y, w, h, r = 0) =>
    `<rect fill="#${color}" x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}"/>`;
export const oval = (color, x, y, rx, ry = rx) =>
    `<ellipse fill="#${color}" cx="${x}" cy="${y}" rx="${rx}" ry="${ry}"/>`;
export const at = (x, y, scale, art) =>
    `<g transform="translate(${x} ${y}) scale(${scale})">${art}</g>`;
export const mirror = art => art + `<g transform="translate(644 0) scale(-1 1)">${art}</g>`;
