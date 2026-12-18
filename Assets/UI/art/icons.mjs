// Two-tone line pictograms. All paths share a 32-unit baseline.
const symbols = {
    inventory: ['M5 12 H27 V27 H5 Z M4 12 L8 5 H24 L28 12 Z M16 5 V12', 'M13 17 H19'],
    microphone: ['M11 9 A5 5 0 0 1 21 9 V15 A5 5 0 0 1 11 15 Z M16 24 V28 M11 28 H21', 'M7 14 V15 A9 9 0 0 0 25 15 V14 M12 10 H15 M12 14 H15'],
    tools: ['M12 19 L5 26 L7 28 L16 20 M19 14 L23 10 L26 9 L28 5 L26 3 L22 5 L21 8 L17 12', 'M5 5 L10 10 L13 7 L9 3 Q17 2 16 11 L28 23 Q30 27 25 28 L12 15 Q3 16 5 5Z'],
    supplies: ['M10 4 H22 V9 H10 Z M11 9 L7 14 V25 Q7 28 10 28 H22 Q25 28 25 25 V14 L21 9', 'M12 20 H20 M16 16 V24'],
    effect: ['M18 3 L7 18 H15 L13 29 L25 13 H17 Z', 'M5 10 L8 6 M24 26 L27 22'],
    offer: ['M4 12 Q4 9 7 9 H25 Q28 9 28 12 V24 Q28 27 25 27 H7 Q4 27 4 24 Z M11 9 V5 H21 V9', 'M4 14 Q16 21 28 14 M14 19 V21 H18 V19'],
    objective: ['M26 16 A11 11 0 1 1 16 5 M21 16 A5 5 0 1 1 16 11', 'M16 16 L27 5 M22 10 V5 L26 2 V6 H30 L27 10 Z'],
    deadline: ['M27 17 A11 11 0 1 1 5 17 A11 11 0 1 1 27 17 Z M13 3 H19 M16 3 V6 M25 9 L28 6', 'M16 11 V17 L21 20'],
    reward: ['M9 5 H23 V12 Q23 20 16 21 Q9 20 9 12 Z M16 21 V27 M10 28 H22', 'M8 8 H3 Q3 17 10 16 M24 8 H29 Q29 17 22 16 M16 10 V14 M14 12 H18'],
    clock: ['M28 16 A12 12 0 1 1 4 16 A12 12 0 1 1 28 16 Z', 'M16 9 V16 L21 19'],
    map: ['M4 8 L12 4 L20 8 L28 4 V24 L20 28 L12 24 L4 28 Z M12 4 V24 M20 8 V28', 'M7 18 L10 15 M15 15 L17 17 M23 15 L25 12'],
    market: ['M6 16 V27 H26 V16 M13 27 V20 H19 V27', 'M7 5 H25 L29 13 Q27 18 22 14 Q19 18 16 14 Q13 18 10 14 Q5 18 3 13 Z M12 6 L10 13 M20 6 L22 13 M16 6 V13'],
    journal: ['M9 4 H26 V28 H9 Q5 28 5 24 V8 Q5 4 9 4 Z M5 25 Q5 22 9 22 H26 M10 5 V21', 'M16 5 V14 L19 11 L22 14 V5'],
    student: ['M3 12 L16 5 L29 12 L16 19 Z M8 16 V23 Q16 28 24 23 V16', 'M28 13 V22'],
    musician: ['M12 23 V8 L26 4 V19 M12 13 L26 9', 'M12 23 A4 3.5 0 1 1 4 23 A4 3.5 0 1 1 12 23 M26 19 A4 3.5 0 1 1 18 19 A4 3.5 0 1 1 26 19'],
    actor: ['M5 5 Q16 9 27 5 V14 Q27 24 16 28 Q5 24 5 14 Z M10 13 L13 14 M19 14 L22 13', 'M12 19 Q16 24 20 19'],
    party: ['M17 11 A5 5 0 1 1 7 11 A5 5 0 1 1 17 11 M3 26 Q3 19 12 19 Q21 19 21 26 Z', 'M21 7 A4 4 0 0 1 21 15 M22 19 Q29 19 29 26 H26'],
    company: ['M3 28 H29 M6 27 V5 H19 V27 M19 13 H26 V27', 'M11 10 H14 M11 15 H14 M11 20 H14 M22 18 H23 M22 22 H23'],
    chat: ['M8 5 H24 Q28 5 28 9 V19 Q28 23 24 23 H14 L6 28 L7 23 Q4 22 4 19 V9 Q4 5 8 5 Z', 'M10 14 H10.5 M16 14 H16.5 M22 14 H22.5'],
    trade: ['M4 11 H27 L21 5 M27 11 L21 17', 'M28 22 H5 L11 16 M5 22 L11 28'],
};

export function icons(draw) {
    for (const [name, [outline, detail]] of Object.entries(symbols)) {
        draw('icons/' + name, 32, 32, `<g fill="none" stroke-width="2.35">
            <path d="${outline}" stroke="#20352f"/>
            <path d="${detail}" stroke="#16766d"/>
        </g>`);
    }
}
