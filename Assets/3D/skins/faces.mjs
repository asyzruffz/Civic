import { box, path, line, oval, mirror, mix, gold, ink, ivory } from './vector.mjs';

const hairlines = {
    crop: 'Q241 154 262 157 Q322 166 380 157 Q408 155 408 215',
    part: 'Q246 170 295 162 L315 153 Q290 180 265 179 Q325 188 356 150 Q385 169 408 215',
    tuft: 'Q240 139 293 154 L276 175 Q307 173 333 159 L322 180 Q353 177 370 151 Q402 144 408 215',
    bob: 'L251 169 L283 173 L289 149 L293 175 L354 174 L361 155 L369 173 L393 170 L408 215',
    long: 'Q247 190 257 173 Q288 150 325 143 Q347 187 390 192 L378 176 L408 215',
    sweep: 'Q263 174 316 151 Q337 184 389 191 Q359 174 356 159 Q385 193 408 215',
    wave: 'Q249 148 326 147 Q314 170 281 173 Q342 185 365 150 Q387 164 408 215',
    curls: 'Q222 169 247 176 Q242 145 272 165 Q283 143 304 163 Q318 136 343 159 Q373 141 373 168 Q411 159 408 215',
};

export function face([skin, hair, cut, details], accent) {
    const has = flag => details.split(' ').includes(flag);
    const shade = mix(skin, '7a192a', 0.33);
    const blush = mix(skin, 'ff7060', 0.4);
    const sheen = mix(hair, ivory, 0.16);
    const brows = mix(hair, ink, 0.37);
    let art = box(skin, 0, 0, 640, 490);
    art += mirror(oval(blush, 263, 244, 13, 6));
    art += mirror(path(shade, 'M195 218 C165 212 164 255 197 258 Q176 233 195 218') +
        oval(shade, 193, 237, 4, 7));
    if (has('gold')) art += mirror(oval(gold, 193, 261, 7) + oval(ivory, 191, 259, 2.5));

    const long = cut === 'long' || cut === 'bob';
    const edge = long ? 'M0 421 Q152 415 220 348 Q249 318 236 215'
        : 'M0 310 Q105 297 166 222 Q187 196 206 219 Q236 263 236 215';
    art += path(hair, edge + ' ' + hairlines[cut] + (long
        ? ' Q398 315 424 348 Q493 415 640 421 V0 H0Z'
        : ' Q407 263 438 219 Q457 196 478 222 Q539 297 640 310 V0 H0Z'));
    if (long) art += mirror(path(sheen, 'M206 250 Q204 307 169 343 Q216 315 206 250'));
    if (cut === 'curls') {
        for (let j = 0; j < 10; j++) {
            art += line(sheen, 6, `M${163 + j * 31} ${136 - (j % 3) * 17} q6 -11 15 -6`);
        }
    } else {
        art += path(sheen, 'M202 148 Q245 85 321 97 Q258 109 240 134 L248 119 Z');
        art += path(has('streak') ? accent : sheen, 'M325 78 Q328 129 396 164 Q345 119 361 91Z');
    }
    if (has('band')) {
        art += line(accent, 25, 'M70 205 Q310 42 574 205');
        art += line(ivory, 5, 'M70 211 Q310 48 574 211');
    }
    if (has('beard')) {
        art += path(mix(skin, hair, 0.56), 'M229 227 Q267 288 301 254 Q322 242 343 254 Q383 285 415 227 Q404 335 322 339 Q240 335 229 227');
    }
    art += mirror(line(brows, has('brows') ? 13 : 8, has('brows')
        ? 'M270 194 L300 201' : 'M271 201 Q282 192 298 198'));
    art += mirror(oval('231824', 287, 221, 8.8, 10) + oval('fff7ec', 289, 217, 2.4));
    if (has('lashes')) art += mirror(path(ink, 'M297 219 Q286 207 273 210 L278 218Z'));
    if (has('freckles')) art += mirror(oval(shade, 269, 241, 3) + oval(shade, 279, 246, 3) + oval(shade, 280, 238, 2.8));
    if (has('round') || has('square') || has('shades')) {
        const frame = has('round') ? 23 : 8;
        art += mirror(line(ink, 6, 'M224 213 L263 218') +
            `<rect x="263" y="202" width="48" height="40" rx="${frame}" stroke="#${ink}" stroke-width="5" fill="${has('shades') ? '#29243e' : 'none'}"/>` +
            line(has('shades') ? '76708d' : ivory, 3, 'M270 215 L276 209'));
        art += line(ink, 5, 'M311 217 Q322 212 333 217');
    }
    art += path(shade, 'M312 240 Q322 238 332 240 Q331 248 322 248 Q313 248 312 240');
    art += line(mix(shade, ink, 0.43), 4.5, has('smile') ? 'M307 256 Q322 272 337 256' : 'M313 259 Q322 263 331 259');
    if (has('moustache')) art += mirror(path(brows, 'M322 250 Q311 244 296 264 Q319 261 322 256Z'));
    return art;
}
