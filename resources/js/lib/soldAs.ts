import type { CatalogueItem, ItemKind, SoldAs } from '@/types';

// Where an item is sold, and whether one is the most of it as an add-on (024 US3).

export const SOLD_AS: { value: SoldAs; label: string; hint: string }[] = [
    {
        value: 'alone',
        label: 'On its own',
        hint: 'On Sell and the Counter. It can be an add-on or a choice too.',
    },
    {
        value: 'add_on',
        label: 'Add-on only',
        hint: 'Only with an item that offers it as an add-on.',
    },
    {
        value: 'choice',
        label: 'Choice only',
        hint: 'Only as a pick in a package.',
    },
];

export const soldAs = (value: SoldAs) =>
    SOLD_AS.find((s) => s.value === value)!;

export type Way = { sold: SoldAs; one_only: boolean };

/** The kinds the owner sets this for: only they can be an add-on or a pick. */
export const hasWay = (kind: ItemKind) =>
    kind === 'product' || kind === 'service';

/** What a new item of `kind` starts with, as the server's `Way::start`. */
export const startingWay = (kind: ItemKind): Way => ({
    sold: 'alone',
    one_only: kind === 'service',
});

export const wayOf = ({ kind, sold, one_only }: CatalogueItem): Way => ({
    sold: sold ?? startingWay(kind).sold,
    one_only: one_only ?? startingWay(kind).one_only,
});

/** Whether `item` can be an add-on of `of`, which a new item is not yet; nor are its other variants. */
export const canBeAddOn = (item: CatalogueItem, of?: CatalogueItem) =>
    item.active &&
    item.id !== of?.id &&
    (!item.family || item.family !== of?.family) &&
    hasWay(item.kind) &&
    item.sold !== 'choice';

/** Whether it is on sale, but nothing on sale offers it. */
export const cannotBeSold = ({
    active,
    sold,
    offered_by = [],
    picked_in = [],
}: CatalogueItem) =>
    active &&
    ((sold === 'add_on' && offered_by.length === 0) ||
        (sold === 'choice' && picked_in.length === 0));
