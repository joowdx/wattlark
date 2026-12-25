import type { Piece, Shades } from '@/components/ItemPicture';

/** A box with round corners. */
const box = (x: number, y: number, w: number, h: number, r: number) =>
    `M${x + r} ${y}L${x + w - r} ${y}A${r} ${r} 0 0 1 ${x + w} ${y + r}L${x + w} ${y + h - r}A${r} ${r} 0 0 1 ${x + w - r} ${y + h}L${x + r} ${y + h}A${r} ${r} 0 0 1 ${x} ${y + h - r}L${x} ${y + r}A${r} ${r} 0 0 1 ${x + r} ${y}Z`;
const disc = (x: number, y: number, r: number) =>
    `M${x - r} ${y}A${r} ${r} 0 1 0 ${x + r} ${y}A${r} ${r} 0 1 0 ${x - r} ${y}Z`;
const white = (d: string, opacity = 0.97): Piece => ({
    d,
    fill: 'white',
    opacity,
});
const light = (d: string, opacity = 1): Piece => ({
    d,
    fill: 'light',
    opacity,
});
const deep = (d: string, opacity = 1): Piece => ({ d, fill: 'deep', opacity });
const line = (
    d: string,
    stroke: Piece['stroke'],
    width: number,
    opacity = 1,
): Piece => ({ d, stroke, width, opacity });

type Option = { name: string; pieces: Piece[] };
export type Page =
    'shifts' | 'voids' | 'held' | 'items' | 'stock' | 'machines' | 'counter';

export const OPTIONS: Record<
    Page,
    { title: string; tint: string; shades: Shades; a: Option; b: Option }
> = {
    shifts: {
        title: 'Shifts',
        tint: '#4B2A86',
        shades: { light: '#b45cff', deep: '#3e1478' },
        a: {
            name: 'A clock with the hours of a shift',
            pieces: [
                white(disc(50, 50, 38)),
                light(disc(50, 50, 30), 0.28),
                light('M50 50L50 20A30 30 0 0 1 75.98 65Z'),
                line('M50 50L50 28M50 50L66 59.2', 'deep', 6.4),
                deep(disc(50, 50, 5)),
            ],
        },
        b: {
            name: 'A time card and a clock',
            pieces: [
                white(
                    'M24 10L52 10L64 22L64 82A7 7 0 0 1 57 89L24 89A7 7 0 0 1 17 82L17 17A7 7 0 0 1 24 10Z',
                ),
                light('M52 10L64 22L55 22A3 3 0 0 1 52 19Z', 0.6),
                line('M27 27L43 27', 'deep', 5),
                line(
                    'M27 41L36 41M44 41L53 41M27 53L36 53M27 65L36 65',
                    'light',
                    5,
                    0.7,
                ),
                deep(disc(66, 65, 23)),
                white(disc(66, 65, 18)),
                line('M66 54.5L66 65L73.5 69.5', 'deep', 4.8),
            ],
        },
    },
    voids: {
        title: 'Voids',
        tint: '#6B4A08',
        shades: { light: '#ffc247', deep: '#6b4a08' },
        a: {
            name: 'A receipt torn in two',
            pieces: [
                white(
                    'M29 9L67 9A6 6 0 0 1 73 15L73 41L64 49L54 41L44 49L34 41L23 49L23 15A6 6 0 0 1 29 9Z',
                ),
                line('M34 22L62 22', 'deep', 5),
                line('M34 33L52 33', 'light', 4.6, 0.85),
                white(
                    'M28.8 60.8L40.9 54.7L49.6 64.1L60.7 57.8L69.3 67.3L79.5 60.8L74.5 92.4L25.1 84.5Z',
                    0.72,
                ),
                line('M36.8 74.3L57.6 77.5', 'deep', 5, 0.65),
            ],
        },
        b: {
            name: 'A sale taken back',
            pieces: [
                white(
                    'M22 15A6 6 0 0 1 28 9L64 9A6 6 0 0 1 70 15L70 86L62 79L54 86L46 79L38 86L30 79L22 86Z',
                ),
                line('M33 23L59 23', 'deep', 5),
                line('M33 36L50 36', 'light', 4.6, 0.85),
                deep(disc(65, 62, 24)),
                line(
                    'M55 57L69.5 57A7.5 7.5 0 0 1 69.5 72L60 72',
                    'white',
                    5.4,
                ),
                line('M60.5 50.5L54 57L60.5 63.5', 'white', 5.4),
            ],
        },
    },
    held: {
        title: 'Held records',
        tint: '#14566b',
        shades: { light: '#5fd0f0', deep: '#0e4f66' },
        a: {
            name: 'A record on pause',
            pieces: [
                white(box(34, 9, 46, 60, 7), 0.5),
                white(box(20, 21, 48, 66, 7)),
                line('M31 35L57 35', 'deep', 5),
                line('M31 48L47 48M31 60L41 60', 'light', 5, 0.85),
                deep(disc(68, 67, 22)),
                line('M61.5 59L61.5 75M74.5 59L74.5 75', 'white', 6.4),
            ],
        },
        b: {
            name: 'An hourglass',
            pieces: [
                white(
                    'M29 20L71 20L71 27C71 40 57 43 57 50C57 57 71 60 71 73L71 80L29 80L29 73C29 60 43 57 43 50C43 43 29 40 29 27Z',
                    0.6,
                ),
                deep(
                    'M35 31L65 31C62.5 40 52.5 42.5 51.6 50L48.4 50C47.5 42.5 37.5 40 35 31Z',
                ),
                deep('M33.5 76C35 66 44 64 50 60C56 64 65 66 66.5 76Z'),
                line('M50 50L50 62', 'deep', 3.2),
                white(box(21, 10, 58, 11, 5)),
                white(box(21, 79, 58, 11, 5)),
            ],
        },
    },
    items: {
        title: 'Item totals',
        tint: '#7A1B4C',
        shades: { light: '#ff5c93', deep: '#701240' },
        a: {
            name: 'Stacks, more of one than another',
            pieces: [
                ...[70, 54].map((y) => white(box(13, y, 22, 13, 4))),
                ...[70, 54, 38].map((y) => white(box(39, y, 22, 13, 4))),
                deep(box(39, 22, 22, 13, 4)),
                white(box(65, 70, 22, 13, 4)),
                white(box(65, 54, 22, 13, 4), 0.55),
                line('M14 89L86 89', 'white', 4),
            ],
        },
        b: {
            name: 'A tally',
            pieces: [
                white(box(17, 16, 66, 73, 8)),
                deep(box(36, 9, 28, 15, 5)),
                line(
                    'M31 38L31 70M43.5 38L43.5 70M56 38L56 70M68.5 38L68.5 70',
                    'deep',
                    5.6,
                ),
                line('M25 64L75 44', 'light', 6),
            ],
        },
    },
    stock: {
        title: 'Stock',
        tint: '#0D5A4D',
        shades: { light: '#22c9a2', deep: '#07514a' },
        a: {
            name: 'A shelf with a gap',
            pieces: [
                white(box(17, 24, 17, 21, 4)),
                white(box(21, 14, 9, 8, 2.5), 0.7),
                light(box(17, 31, 17, 7, 0)),
                white(box(40, 19, 26, 26, 4)),
                deep('M49 19L57 19L57 30L53 27L49 30Z'),
                white(box(17, 58, 26, 22, 4)),
                deep('M26 58L34 58L34 68L30 65L26 68Z'),
                {
                    d: box(51.5, 58.5, 28, 20, 4),
                    stroke: 'white',
                    width: 3,
                    opacity: 0.45,
                },
                line('M12 49L88 49M12 84L88 84', 'white', 5.6),
            ],
        },
        b: {
            name: 'A box',
            pieces: [
                white('M50 10L86 27L50 44L14 27Z'),
                white('M14 32L47.5 48L47.5 90L17 75.6A5 5 0 0 1 14 71Z', 0.8),
                white('M86 32L52.5 48L52.5 90L83 75.6A5 5 0 0 0 86 71Z', 0.55),
                light('M29 20L38 15.6L74 32.7L74 49L65 53.3L65 37Z'),
                line('M22 62L35 68.2', 'deep', 5),
            ],
        },
    },
    machines: {
        title: 'Machines',
        tint: '#7D2013',
        shades: { light: '#ff7b42', deep: '#7d2013' },
        a: {
            name: 'A washer, checked',
            pieces: [
                white(box(16, 11, 58, 77, 8)),
                deep(disc(63, 22, 4)),
                line('M26 22L38 22', 'light', 5, 0.7),
                line('M16 33L74 33', 'light', 2.4, 0.5),
                deep(disc(45, 59, 20)),
                light(
                    'M25.2 57Q35 50 45 57Q55 64 64.8 57A20 20 0 0 1 25.2 57Z',
                ),
                deep(disc(73, 73, 18.5)),
                white(disc(73, 73, 15)),
                line('M66 73.5L71 78.5L80 68', 'deep', 5),
            ],
        },
        b: {
            name: 'A washer against its receipt',
            pieces: [
                white(
                    'M56 24L82 24A5 5 0 0 1 87 29L87 88L80 82L73 88L66 82L59 88L52 82L52 28Z',
                    0.6,
                ),
                line('M69 38L78 38M69 50L78 50M69 62L78 62', 'deep', 4.6, 0.8),
                white(box(12, 11, 50, 71, 8)),
                deep(disc(52, 21, 3.8)),
                line('M21 21L32 21', 'light', 4.6, 0.7),
                line('M12 31L62 31', 'light', 2.4, 0.5),
                deep(disc(37, 56, 18)),
                light(
                    'M19.2 54Q28 48 37 54Q46 60 54.8 54A18 18 0 0 1 19.2 54Z',
                ),
            ],
        },
    },
    counter: {
        title: 'Counter',
        tint: '#27479C',
        shades: { light: '#5b8cff', deep: '#172f73' },
        a: {
            name: 'A till, plainer than now',
            pieces: [
                white(box(27, 10, 46, 25, 6)),
                deep(box(33, 16, 34, 13, 3)),
                white(
                    'M25 40L75 40A6 6 0 0 1 80.8 44.5L87 67L13 67L19.2 44.5A6 6 0 0 1 25 40Z',
                ),
                line(
                    'M34 49L36 49M49 49L51 49M64 49L66 49M31 58.5L33 58.5M49 58.5L51 58.5M67 58.5L69 58.5',
                    'deep',
                    5.4,
                ),
                white(
                    'M13 71L87 71L87 82A7 7 0 0 1 80 89L20 89A7 7 0 0 1 13 82Z',
                    0.7,
                ),
                line('M42 80L58 80', 'deep', 5),
            ],
        },
        b: {
            name: 'A counter bell',
            pieces: [
                line('M20 28L13 21M80 28L87 21M50 14L50 8', 'white', 5, 0.6),
                white(box(43, 22, 14, 9, 4)),
                white(box(46.5, 28, 7, 10, 0)),
                white('M16 70A34 34 0 0 1 84 70Z'),
                line('M28.5 62A23 23 0 0 1 42 47.5', 'light', 5, 0.75),
                deep(box(12, 74, 76, 13, 6)),
            ],
        },
    },
};
