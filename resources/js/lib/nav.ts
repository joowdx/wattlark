// The four sections of the owner screens (the sidebar) and where each leads for a
// shop. URLs come from Wayfinder (contracts/ui-pages.md "Client contract"); a section appears in
// the bar once its page and route exist (T080 onward fill this in), so the bar never links to a
// page that is not there.

import EventsController from '@/actions/App/Http/Controllers/Web/EventsController';
import { destroy } from '@/actions/App/Http/Controllers/Web/LoginController';
import { index as machines } from '@/actions/App/Http/Controllers/Web/MachinesController';
import StatusController from '@/actions/App/Http/Controllers/Web/StatusController';
import { show as system } from '@/actions/App/Http/Controllers/Web/SystemController';

export type Section = 'status' | 'events' | 'setup' | 'system';

export const SECTIONS: readonly { section: Section; label: string }[] = [
    { section: 'status', label: 'Status' },
    { section: 'events', label: 'Events' },
    { section: 'setup', label: 'Setup' },
    { section: 'system', label: 'System' },
];

/** The Wayfinder URL of a section for a shop, once the route exists. */
const ROUTES: Partial<Record<Section, (shopId: number) => string>> = {
    status: (shopId) => StatusController.url(shopId),
    events: (shopId) => EventsController.url(shopId),
    setup: (shopId) => machines.url(shopId),
    system: () => system.url(),
};

export function sectionHref(section: Section, shopId: number): string | null {
    return ROUTES[section]?.(shopId) ?? null;
}

/** `POST /logout`. */
export function logoutHref(): string | null {
    return destroy.url();
}
