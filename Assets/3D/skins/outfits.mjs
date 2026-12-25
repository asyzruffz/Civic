import { at, box, gold, ink, ivory, line, mirror, mix, oval, path } from './vector.mjs';

const star = 'M0 -35 L10 -11 L35 -10 L16 7 L22 32 L0 18 L-22 32 L-16 7 L-35 -10 L-10 -11 Z';
const bolt = 'M-3 -36 H22 L3 -8 H24 L-15 38 L-5 6 H-24 Z';

function badge(x, y, color) {
    return at(x, y, 1, box(ivory, -17, -18, 34, 39, 4) + box(color, -17, -18, 34, 9, 2) +
        oval(color, -7, 0, 4) + box(color, -13, 5, 12, 7, 2) + line(ink, 3, 'M3 0 H11 M3 7 H9'));
}

function flower(x, y, color) {
    return at(x, y, 1, [-1, 1].map(i => oval(color, 0, i * 10, 8) +
        oval(color, i * 10, 0, 8)).join('') + oval('b94240', 0, 0, 6));
}

export function outfit(style, skin, cloth, trim, cuff) {
    const dark = mix(cloth, ink, 0.31), light = mix(cloth, ivory, 0.32);
    const is = (...names) => names.includes(style);
    const buttons = (x, y, n, color) => Array.from({length: n}, (_, i) =>
        oval(color, x, y + 34 * i, 5)).join('');
    const pocket = path(dark, 'M257 843 H298 V882 L278 892 L257 882Z') +
        box(light, 257, 843, 41, 12, 2) + oval(trim, 278, 850, 3);
    const zip = line(dark, 9, 'M322 789 V1019') + line(ivory, 2, 'M322 795 V1019') +
        box(trim, 317, 805, 10, 19, 3);
    const pass = line(dark, 9, 'M282 759 L322 868 L362 759') +
        line(trim, 5, 'M282 759 L322 868 L362 759') + badge(322, 881, ink);
    const reflect = y => box(trim, 211, y, 222, 23) + box(ivory, 211, y + 7, 222, 9);
    const bib = color => mirror(line(color, 15, 'M273 686 Q273 743 287 838')) +
        box(color, 260, 826, 124, 198, 8) + mirror(oval(gold, 285, 839, 6)) +
        path(mix(color, ink, 0.35), 'M279 891 H365 V942 L322 961 L279 942Z') +
        line(ivory, 3, 'M283 898 H361');
    const strap = color => line(color, 28, 'M419 504 L269 699 Q243 747 269 792 L415 1001') +
        line(mix(color, ivory, 0.29), 4, 'M413 504 L263 699 Q237 747 263 792 L409 1001') +
        box(gold, 309, 851, 28, 15, 3);
    const blazer = shirt => path(shirt, 'M271 745 H373 L322 916Z') +
        mirror(path(light, 'M274 748 L250 803 L272 806 L257 824 L322 918Z')) +
        line(dark, 4, 'M322 920 V1015') + buttons(332, 934, 2, trim);
    const tie = path(trim, 'M305 775 H339 L328 798 L334 867 L322 903 L310 867 L316 798Z');
    const bow = mirror(path(trim, 'M322 797 L288 781 V816 L322 807Z')) + oval(dark, 322, 800, 10);
    const pin = at(373, 820, 0.27, path(gold, star));
    const bag = box('8d4933', 353, 917, 76, 105, 8) + box('c97d44', 353, 917, 76, 44, 8) +
        box(gold, 381, 948, 15, 22, 2);
    const headset = mirror(line(ink, 10, 'M278 742 Q234 819 309 830') +
        box(ink, 266, 818, 27, 42, 10) + box(trim, 267, 823, 10, 29, 5));
    const stripes = (ys, width = 20) => ys.map(y => box(trim, 210, y, 224, width)).join('');
    let art = box(cloth, 0, 489, 640, 535);
    art += mirror(box(skin, 0, 545, cuff, 302) + box(dark, cuff, 551, 14, 286) +
        box(trim, cuff + 14, 551, 6, 286));
    art += mirror(path(dark, 'M211 564 L228 615 L223 718 L241 807 L217 850 L210 825Z'));
    art += line(dark, 9, 'M215 531 Q322 550 429 531');
    art += line(light, 5, 'M215 973 Q322 988 429 973');
    if (is('firefighter', 'paramedic', 'safety', 'engineer')) {
        art += reflect(568) + reflect(658) + reflect(909) + reflect(971);
        art += mirror(box(trim, cuff + 34, 628, 28, 194) + box(ivory, cuff + 42, 628, 11, 194));
        art += mirror(line(trim, 17, 'M254 685 V811') + line(ivory, 7, 'M254 685 V811'));
        art += zip + pocket;
        if (style === 'paramedic') {
            const medical = path(ivory, 'M-9 -27 H9 V-9 H27 V9 H9 V27 H-9 V9 H-27 V-9 H-9Z');
            art += at(365, 862, 0.66, medical) + at(322, 624, 1, medical);
        } else if (style === 'engineer') {
            art += badge(368, 859, ink) + mirror(line(ink, 5, 'M296 693 L322 575'));
        } else {
            art += at(366, 857, 0.6, path(trim, star)) + box(ink, 275, 602, 94, 39, 6);
            art += line(trim, 9, 'M291 628 L305 615 L320 628 L335 615 L350 628');
        }
    } else if (is('accountant', 'entrepreneur', 'politician', 'actor', 'entertainer', 'host')) {
        art += blazer(style === 'entrepreneur' ? ink : ivory);
        if (is('accountant', 'politician')) art += tie;
        if (is('actor', 'entertainer')) art += bow + mirror(buttons(275, 872, 4, gold));
        if (is('host', 'entrepreneur')) art += line(gold, 6, 'M291 776 Q322 882 353 776') + oval(gold, 322, 835, 9);
        if (is('politician', 'entrepreneur')) art += pin + box(ivory, 355, 860, 36, 7);
        if (style === 'accountant') art += mirror(line(ivory, 3, 'M246 849 L261 1012 M267 882 L282 1011 M288 906 L303 1011'));
        if (style === 'entertainer') art += mirror(at(279, 844, 0.53, path(gold, star))) + at(322, 615, 1.15, path(gold, star));
        if (style === 'actor') art += mirror(line(gold, 6, 'M245 736 V807 L276 832') + box(gold, 233, 783, 43, 15, 5));
        if (style === 'host') art += badge(365, 854, 'bc3753');
    } else if (is('mariner', 'knit', 'checker', 'team', 'track', 'floral', 'sun', 'moon', 'record', 'peaks', 'rain')) {
        if (style === 'mariner') art += stripes([529, 580, 631, 682, 815, 866, 917, 968]);
        if (style === 'knit') {
            for (const y of [629, 858, 962]) {
                art += line(trim, 7, `M216 ${y} l26 -23 26 23 26 -23 26 23 26 -23 26 23 26 -23 26 23`);
                for (let x = 243; x < 430; x += 52) art += oval(trim, x, y, 6);
            }
        }
        if (style === 'checker') {
            for (let y = 0; y < 3; y++) for (let x = 0; x < 8; x++) {
                if ((x + y) % 2 === 0) art += box(trim, 218 + x * 26, 825 + y * 26, 26, 26);
            }
        }
        if (style === 'team') art += mirror(box(trim, 154, 618, 19, 217)) +
            path(trim, 'M284 823 H361 V846 L321 927 H296 L336 846 H284Z');
        if (is('track', 'rain')) art += mirror(line(trim, 18, 'M51 730 H232 L322 859')) +
            mirror(line(dark, 9, 'M247 934 L280 958')) + zip;
        if (style === 'rain') art += box(trim, 226, 557, 192, 102, 48) + buttons(338, 842, 4, dark);
        if (style === 'floral') {
            for (const y of [591, 663, 833, 904, 975]) {
                for (let x = 241 + (y % 2) * 30; x < 423; x += 61) art += flower(x, y, trim);
            }
        }
        if (style === 'sun') art += oval(trim, 322, 846, 44) + stripes([852, 878, 899], 10) +
            box(cloth, 279, 862, 86, 15);
        if (style === 'peaks') art += path(trim, 'M242 903 L297 821 L322 858 L351 813 L402 903Z') +
            path(ivory, 'M328 850 L351 813 L372 849 L350 841Z');
        if (style === 'moon') art += oval(trim, 318, 865, 49) + oval(cloth, 343, 845, 44) +
            at(354, 840, 0.46, path(ivory, star));
        if (style === 'record') art += oval(trim, 322, 868, 53) + oval(ivory, 322, 868, 21) + oval(trim, 322, 868, 7);
    } else {
        switch (style) {
            case 'student':
                art += mirror(line('773f39', 25, 'M279 572 Q230 763 276 911') +
                    box(trim, 256, 828, 25, 16, 3)) + box('a35737', 246, 527, 152, 140, 24) +
                    box('ce8152', 246, 604, 152, 65, 22) + box(gold, 310, 597, 24, 27, 4) +
                    path(trim, 'M286 822 H358 V869 L322 898 L286 869Z') + at(322, 856, 0.66, path(cloth, star));
                break;
            case 'musician':
                art += path(trim, 'M300 839 L360 818 V889 H349 V843 L311 856 V905 H300Z') +
                    oval(trim, 293, 905, 18, 13) + oval(trim, 342, 889, 18, 13) + mirror(box(trim, 138, 611, 10, 219));
                break;
            case 'cook':
                art += line(dark, 5, 'M278 768 L367 826 V940') + mirror(buttons(294, 824, 4, ink)) +
                    box(trim, 210, 940, 224, 39) + box(trim, 210, 532, 224, 39) +
                    path(trim, 'M260 743 H384 L314 836Z');
                break;
            case 'doctor':
                art += blazer(trim) + line(ink, 7, 'M281 745 Q241 856 277 860 Q311 860 291 767 M364 747 Q390 774 364 849') +
                    oval(ink, 364, 853, 14) + oval(light, 364, 853, 8) + badge(366, 899, trim);
                break;
            case 'police-officer':
                art += mirror(pocket) + buttons(322, 815, 4, trim) + mirror(box(ink, 207, 718, 69, 27, 8)) +
                    path(trim, 'M351 807 H384 V833 L367 843 L351 833Z') +
                    box(ink, 210, 947, 224, 38) + box(trim, 302, 952, 40, 27, 4);
                break;
            case 'electrician':
                art += mirror(line(ink, 19, 'M268 616 V887')) + box(ink, 215, 918, 214, 63) +
                    at(322, 853, 1.17, path(ink, bolt)) + mirror(box(trim, 254, 929, 32, 34, 5));
                break;
            case 'inventor':
                art += bib('79483c') + mirror(oval(ink, 293, 811, 25) + oval(trim, 293, 811, 20) +
                    oval('36677e', 293, 811, 13) + oval(ivory, 298, 805, 4)) + at(322, 930, 0.55, path(gold, bolt));
                break;
            case 'apron':
            case 'bib':
                art += bib(trim) + flower(322, 867, gold);
                break;
            case 'journalist':
                art += mirror(line(ink, 8, 'M275 751 L313 888')) + mirror(pocket) +
                    box(ink, 276, 871, 92, 60, 9) + box(ink, 306, 859, 32, 15, 3) +
                    oval(trim, 322, 901, 25) + oval('32566f', 322, 901, 18) + oval(ivory, 328, 896, 5);
                break;
            case 'clerk':
                art += blazer(ivory) + tie + badge(367, 853, ink) + pocket;
                break;
            case 'technician':
            case 'repair':
            case 'workshirt':
                art += mirror(pocket) + zip + mirror(line(trim, 14, 'M209 783 L277 809'));
                art += line(trim, 6, 'M264 849 V824 M279 849 V834');
                if (style === 'repair') art += pass;
                if (style === 'technician') art += at(369, 862, 0.45, path(trim, bolt));
                break;
            case 'courier':
            case 'satchel':
                art += stripes([573, 862], 13) + strap(style === 'courier' ? trim : '8b4b34') + bag;
                if (style === 'courier') art += box(ivory, 246, 825, 46, 31) + line(ink, 4, 'M248 827 L269 843 L290 827');
                break;
            case 'social-worker':
            case 'event-planner':
                art += pass + mirror(line(dark, 8, 'M260 918 L289 944'));
                art += style === 'event-planner' ? flower(370, 841, trim)
                    : path(trim, 'M276 852 Q238 827 276 824 Q309 817 276 852Z');
                break;
            case 'designer':
                art += bib('283152') + line('f45761', 10, 'M298 898 L289 858') +
                    line(gold, 10, 'M313 898 V850') + line('67e4bc', 10, 'M328 898 L336 865');
                break;
            case 'producer':
                art += headset + box(ivory, 280, 873, 84, 56) + box(ink, 286, 889, 72, 34);
                for (let i = 0; i < 5; i++) art += line(ink, 7, `M${285 + 16 * i} 884 l8 -9`);
                break;
            case 'dispatcher':
                art += headset + pass + pocket;
                break;
            case 'echo':
                art += headset + line(trim, 9, 'M251 883 H281 L295 855 L315 924 L339 846 L358 883 H393');
                break;
            default: throw new Error('Unknown outfit ' + style);
        }
    }
    art += path(dark, 'M271 723 L322 704 L373 723 L357 778 L322 803 L287 778Z') +
        path(skin, 'M280 724 L322 713 L364 724 L353 768 L322 788 L291 768Z');
    return art;
}
