// The sections of the owner screens (the sidebar) and where each leads for a shop. URLs come
// from @/lib/routes (contracts/ui-pages.md "Client contract").

import {
    machines,
    queues,
    sessions,
    shifts,
    shopEvents,
    shopStatuses,
    system,
} from '@/lib/routes';

export type Section =
    'sales' | 'queue' | 'status' | 'events' | 'setup' | 'system';

export const SECTIONS: readonly { section: Section; label: string }[] = [
    { section: 'sales', label: 'Sales' },
    { section: 'queue', label: 'Queue' },
    { section: 'status', label: 'Status' },
    { section: 'events', label: 'Events' },
    { section: 'setup', label: 'Setup' },
    { section: 'system', label: 'System' },
];

const ROUTES: Partial<Record<Section, (shopId: string) => string>> = {
    sales: (shopId) => shifts.index.url(shopId),
    queue: (shopId) => queues.show.url(shopId),
    status: (shopId) => shopStatuses.show.url(shopId),
    events: (shopId) => shopEvents.index.url(shopId),
    setup: (shopId) => machines.index.url(shopId),
    system: () => system.show.url(),
};

export function sectionHref(section: Section, shopId: string): string | null {
    return ROUTES[section]?.(shopId) ?? null;
}

/** `POST /logout`. */
export function logoutHref(): string | null {
    return sessions.destroy.url();
}
