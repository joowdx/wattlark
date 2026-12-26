import type { PageLayout } from '@/layouts/AppLayout';

/** The pages of Sales in the order of their tabs, each with a colour of its own (019 FR-033). */
export const SALES = {
    shifts: { name: 'Shifts', tint: '#4B2A86' },
    payments: { name: 'Payments', tint: '#4A5A10' },
    voids: { name: 'Voids', tint: '#6B4A08' },
    held: { name: 'Held', tint: '#7D2013' },
    items: { name: 'Items', tint: '#7A1B4C' },
    stock: { name: 'Stock', tint: '#1F5A2A' },
    machines: { name: 'Machines', tint: '#14566B' },
    counter: { name: 'Counter', tint: '#27479C' },
};

export type SalesPage = keyof typeof SALES;

/** The layout of a page of Sales, or of one opened from it, which has a title of its own. */
export function salesLayout(
    page: SalesPage,
    title = SALES[page].name,
): PageLayout {
    return { title, section: 'sales', tint: SALES[page].tint };
}
