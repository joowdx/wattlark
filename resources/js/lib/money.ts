const SYMBOLS: Record<string, string> = { PHP: '₱', USD: '$', EUR: '€' };

/**
 * An amount as the server writes it (`Money::format`): `₱1,240.50`. Only for the running total of
 * a sale being rung up; every stored amount comes from the server with its words.
 */
export function moneyText(minor: number, currency: string): string {
    const [whole, cents] = (Math.abs(minor) / 100).toFixed(2).split('.');
    const grouped = whole.replace(/\B(?=(\d{3})+$)/g, ',');

    return `${minor < 0 ? '-' : ''}${SYMBOLS[currency] ?? `${currency} `}${grouped}.${cents}`;
}
