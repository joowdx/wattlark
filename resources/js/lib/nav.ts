// The sections of the owner screens (the sidebar) and where each leads for a shop. URLs come
// from @/lib/routes (contracts/ui-pages.md "Client contract").

import {
    counters,
    machines,
    sessions,
    shopEvents,
    shopStatuses,
    system,
} from '@/lib/routes';
import type { Role } from '@/types';

export type Section = 'sales' | 'status' | 'events' | 'setup' | 'system';

export const SECTIONS: readonly { section: Section; label: string }[] = [
    { section: 'sales', label: 'Sales' },
    { section: 'status', label: 'Status' },
    { section: 'events', label: 'Events' },
    { section: 'setup', label: 'Setup' },
    { section: 'system', label: 'System' },
];

const ROUTES: Partial<Record<Section, (shopId: string) => string>> = {
    sales: (shopId) => counters.show.url(shopId),
    status: (shopId) => shopStatuses.show.url(shopId),
    events: (shopId) => shopEvents.index.url(shopId),
    setup: (shopId) => machines.index.url(shopId),
    system: () => system.show.url(),
};

/** An attendant reaches only the counter (003 research R12). */
export function sectionsFor(role: Role | null): typeof SECTIONS {
    return role === 'attendant'
        ? SECTIONS.filter((s) => s.section === 'sales')
        : SECTIONS;
}

export function sectionHref(section: Section, shopId: string): string | null {
    return ROUTES[section]?.(shopId) ?? null;
}

/** `POST /logout`. */
export function logoutHref(): string | null {
    return sessions.destroy.url();
}
