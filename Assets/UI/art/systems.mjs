import { lift, path, recess, shadow } from './shapes.mjs';

export function systems(draw) {
    const panel = 'M12 38 Q12 10 40 10 H118 Q144 10 144 36 V82 Q144 108 118 108 H66 C55 108 55 102 44 102 H38 Q12 102 12 76Z';
    const inset = 'M19 38 Q19 17 40 17 H118 Q137 17 137 36 V82 Q137 100 118 100 H66 C55 100 55 94 44 94 H38 Q19 94 19 76Z';
    draw('panel', 156, 124, lift(panel) + path(panel, 'url(#face)', 'url(#rim)', 2) + recess(inset)
        + path('M22 88 Q27 98 40 98 H44 C55 98 55 104 66 104 H72', 'none', 'url(#sea)', 3));

    const chip = 'M28 6 H82 Q98 6 91 20 L84 33 Q80 41 69 41 H17 Q3 41 9 29 L17 14 Q21 6 28 6Z';
    draw('counter', 100, 52, shadow(chip, 1, 3, 3, .4) + path(chip, 'url(#ink)', 'url(#well)', 1.5));
    const bar = 'M36 9 H124 L148 9 Q166 9 166 28 V32 Q166 51 148 51 H20 Q3 51 11 36 L20 18 Q24 9 36 9Z';
    draw('hud', 176, 66, lift(bar) + path(bar, 'url(#face)', 'url(#rim)', 2)
        + path('M14 40 L24 20 Q27 13 36 13 H45', 'none', 'url(#sea)', 4));
    const bubble = 'M10 26 Q10 7 29 7 H85 Q104 7 104 26 V45 Q104 64 85 64 H36 Q23 73 10 69 Q19 64 16 59 Q10 54 10 45Z';
    draw('message', 116, 82, lift(bubble) + path(bubble, 'url(#face)', 'url(#rim)', 2));
    const slot = 'M9 28 Q9 7 30 7 H75 Q95 7 95 27 V61 Q95 67 90 72 L73 89 Q68 94 61 94 H30 Q9 94 9 73Z';
    const pocket = 'M16 28 Q16 14 30 14 H74 Q88 14 88 28 V60 Q88 64 84 68 L69 83 Q65 87 60 87 H30 Q16 87 16 73Z';
    for (const active of [false, true]) {
        draw(active ? 'equipped' : 'slot', 104, 106, lift(slot)
            + path(slot, active ? 'url(#teal)' : 'url(#face)', active ? 'url(#sea)' : 'url(#rim)', 2)
            + recess(pocket) + (active ? path('M68 63 L73 68 L84 56', 'none', '#0e625f', 4) : ''));
    }
    const pin = 'M8 30 A24 24 0 1 1 56 30 C56 45 42 51 35 63 Q32 68 29 63 C22 51 8 45 8 30Z';
    draw('marker', 64, 80, lift(pin) + path(pin, 'url(#teal)', 'url(#sea)', 2)
        + '<circle cx="32" cy="30" r="18" fill="url(#face)" stroke="url(#well)" stroke-width="2"/>');
    const node = 'M36 8 Q44 4 52 8 L74 21 Q80 25 80 33 V53 Q80 61 74 65 L52 78 Q44 82 36 78 L14 65 Q8 61 8 53 V33 Q8 25 14 21Z';
    draw('career', 88, 90, lift(node) + path(node, 'url(#face)', 'url(#rim)', 2)
        + path('M15 34 V33 Q15 28 20 25 L39 14 Q44 11 49 14 L68 25', 'none', 'url(#sea)', 4));

    const page = 'M13 22 Q13 12 23 12 H150 Q163 12 163 25 V40 L143 60 H23 Q13 60 13 50Z';
    const bookmark = 'M30 9 H49 V45 L39 38 L30 45Z';
    draw('journal', 176, 76, lift(page) + path(page, 'url(#face)', 'url(#rim)', 2)
        + path('M143 59 L143 49 Q143 40 151 40 H162Z', 'url(#rim)', 'url(#well)')
        + shadow(bookmark, 1, 3, 1.8, .35) + path(bookmark, 'url(#teal)', 'url(#sea)', 1)
        + path('M36 19 L39 15 L42 19 L39 23Z', '#fffcf7'));

    const ribbon = 'M19 38 H53 L61 72 L48 67 L42 77 L36 58 L30 77 L24 67 L11 72Z';
    const medal = 'M36 6 A28 28 0 1 1 35.99 6Z';
    draw('reward', 72, 88, shadow(ribbon, 0, 4, 3, .32)
        + path(ribbon, 'url(#teal)', '#0e625f') + lift(medal)
        + path(medal, 'url(#face)', 'url(#rim)', 2)
        + '<circle cx="36" cy="34" r="22" fill="url(#paper)" stroke="url(#well)" stroke-width="3"/>');

    const disc = 'M38 7 A31 31 0 1 1 37.99 7Z';
    draw('member', 76, 80, lift(disc) + path(disc, 'url(#face)', 'url(#rim)', 2)
        + '<circle cx="38" cy="38" r="25" fill="url(#paper)" stroke="url(#well)" stroke-width="2"/>');
    const seal = 'M16 3 A12 12 0 1 1 15.99 3Z';
    draw('ready', 32, 32, shadow(seal, 1, 2, 1.8, .44)
        + path(seal, 'url(#teal)', '#fffdf8', 2)
        + path('M10 15 L14 19 L22 11', 'none', '#fffdf8', 2.8));
}
