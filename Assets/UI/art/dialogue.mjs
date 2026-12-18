import { lift, path, recess, shadow } from './shapes.mjs';

export function dialogue(draw) {
    // The middle horizontal and vertical strips are straight for nine-slicing.
    const shell = 'M20 74 Q20 18 76 18 H308 Q364 18 364 74 V124 Q364 176 312 176 H265 C250 176 250 187 235 187 H149 C134 187 134 176 119 176 H72 Q20 176 20 124Z';
    const bed = 'M33 74 Q33 30 77 30 H307 Q351 30 351 74 V120 Q351 160 311 160 H265 C249 160 249 171 233 171 H151 C135 171 135 160 119 160 H73 Q33 160 33 120Z';
    const light = 'M26 92 V74 Q26 23 76 23 H122 L112 34 H78 Q36 34 36 74 V92 Q31 114 26 92Z';
    const rail = 'M226 177 H233 C249 177 249 166 265 166 H309 Q344 166 354 139';
    draw('dialogue/frame', 384, 216,
        shadow(shell, 4, 10, 8, .41) + shadow(shell, 2, 5, 3, .32)
        + shadow(shell, -4, -4, 5, .85, '#fff')
        + path(shell, 'url(#rim)', 'url(#rim)', 2)
        + path(shell, 'url(#face)', 'url(#rim)', 2, 'transform="translate(-1 -4)"')
        + path(light, '#54b89e', 'none', 0, 'filter="url(#b5)"')
        + path(light, 'url(#sea)', '#e3f9e9', 1)
        + path(rail, 'none', '#57ad91', 8, 'filter="url(#b3)"')
        + path(rail, 'none', '#fff', 6) + path(rail, 'none', 'url(#sea)', 4)
        + recess(bed)
        + path('M31 91 V74 Q31 28 77 28 H117', 'none', '#219782', 3)
        + path('M33 96 V74 Q33 30 77 30 H116', 'none', '#e3f9e9', 1.5)
        + path('M44 148 Q55 161 73 161 H119 C135 161 135 172 151 172 H233', 'none', '#fff', 2));

    const plate = 'M44 8 H109 Q123 8 116 20 L97 50 Q93 57 83 57 H23 Q9 57 16 45 L35 15 Q38 8 44 8Z';
    const fin = 'M168 12 H177 Q181 12 178 17 L158 48 Q156 51 152 51 H143 Q139 51 142 46 L162 15 Q164 12 168 12Z';
    draw('dialogue/speaker', 182, 72,
        [-34, -12].map(x => `<g transform="translate(${x} 0)">${lift(fin)}${path(fin, 'url(#face)', 'url(#rim)', 2)}</g>`).join('')
        + lift(plate) + path(plate, 'url(#teal)', 'url(#sea)', 2)
        + path('M16 46 L35 15 Q38 8 44 8 H109 Q116 8 117 12', 'none', '#82ceac', 1.4)
        + path('M16 53 Q18 57 23 57 H83 Q93 57 97 50 L114 24', 'none', '#084642', 2));

    const next = 'M10 48 C33 32 29 10 51 10 H83 Q104 10 100 30 Q96 51 72 51 H12 Q7 51 10 48Z';
    const skip = 'M10 25 Q10 8 27 8 H50 Q67 8 67 25 V37 Q67 54 50 54 H27 Q10 54 10 37Z';
    const down = 'M54 25 H73 Q76 25 74 28 L65 38 Q63 40 61 38 L53 28 Q51 25 54 25Z';
    const arrows = 'M27 22 Q27 20 29 21 L40 30 Q41 31 40 32 L29 41 Q27 42 27 40Z M40 22 Q40 20 42 21 L53 30 Q54 31 53 32 L42 41 Q40 42 40 40Z';
    for (const [name, w, shape, mark] of [['continue', 112, next, down], ['skip', 78, skip, arrows]]) {
        for (const state of ['idle', 'hover', 'pressed']) {
            const pressed = state === 'pressed';
            const hover = state === 'hover';
            const face = pressed ? 'url(#well)' : hover ? 'url(#teal)' : 'url(#face)';
            const glyph = hover ? '#fff' : pressed ? '#20352f' : 'url(#teal)';
            draw('dialogue/' + name + '-' + state, w, 68,
                `<g transform="translate(0 ${pressed ? 3 : hover ? -2 : 0})">`
                + (pressed ? shadow(shape, 0, 1, 1.8, .28) : lift(shape))
                + path(shape, face, hover ? 'url(#sea)' : 'url(#rim)', 2.5)
                + path(mark, glyph, hover ? '#fffcf7' : '#164741', .9) + '</g>');
        }
    }
}
