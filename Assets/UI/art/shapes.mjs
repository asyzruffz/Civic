export function path(d, fill, stroke = 'none', width = 1, extra = '') {
    return `<path d="${d}" fill="${fill}" stroke="${stroke}" stroke-width="${width}" ${extra}/>`;
}

export function shadow(d, x, y, blur, opacity, color = '#493a2d') {
    return path(d, color, 'none', 0,
        `transform="translate(${x} ${y})" filter="url(#b${blur})" opacity="${opacity}"`);
}

export function lift(d) {
    return shadow(d, -2, -2, 3, 0.8, '#fff') + shadow(d, 2, 6, 5, 0.36)
        + shadow(d, 1, 3, 1.8, 0.32);
}

export function recess(d) {
    return `<clipPath id="inside"><path d="${d}"/></clipPath>`
        + path(d, 'url(#paper)', 'url(#well)', 2)
        + '<g clip-path="url(#inside)">'
        + path(d, 'none', '#988673', 7, 'transform="translate(1 3)" filter="url(#b5)" opacity=".56"')
        + path(d, 'none', '#fff', 4, 'transform="translate(-1 -2)" filter="url(#b3)"')
        + '</g>';
}
