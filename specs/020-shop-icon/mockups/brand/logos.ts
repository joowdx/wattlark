const svg = (size: string, drawing: string) =>
    `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${size}">${drawing}</svg>`)}`;

const bubbles = (large: string, small: string) =>
    `<circle cx="40" cy="58" r="21" fill="${large}"/><circle cx="67" cy="42" r="13" fill="${small}"/><circle cx="66" cy="70" r="7" fill="${large}"/><circle cx="42" cy="25" r="6" fill="${small}"/>`;

/** Logos as a shop may have them, all with nothing behind them. */
export const LOGOS = {
    none: null,
    colour: svg('100 100', `<circle cx="50" cy="50" r="50" fill="#0b5fa5"/>${bubbles('#fff', '#8fd3ff')}`),
    white: svg(
        '100 100',
        `<circle cx="50" cy="50" r="45" fill="none" stroke="#fff" stroke-width="7"/>${bubbles('#fff', '#fff')}`,
    ),
    wide: svg(
        '330 90',
        '<circle cx="32" cy="50" r="26" fill="#0b5fa5"/><circle cx="62" cy="24" r="13" fill="#38a3e8"/><text x="84" y="62" font-family="Avenir Next, Verdana, sans-serif" font-size="36" font-weight="700" fill="#0b3d6b">Fresh Bubbles</text>',
    ),
};
export type Logo = keyof typeof LOGOS;
