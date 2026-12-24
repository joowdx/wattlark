import { expect, it } from 'vitest';
import { moneyText } from '@/lib/money';

it('f011 AS4-1 writes an amount as the server does', () => {
    expect(moneyText(0, 'PHP')).toBe('₱0.00');
    expect(moneyText(124050, 'PHP')).toBe('₱1,240.50');
    expect(moneyText(-123456789, 'USD')).toBe('-$1,234,567.89');
    expect(moneyText(99905, 'JPY')).toBe('JPY 999.05');
});
