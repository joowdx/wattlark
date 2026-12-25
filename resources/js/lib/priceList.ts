import type { CatalogueItem } from '@/types';

/** What both shapes of the price list are given: a table when wide, rows when narrow. */
export type PriceListProps = {
    items: CatalogueItem[];
    currency: string;
    /** The shop's time zone. */
    tz: string;
    /** The item now being put back. */
    busy: string | null;
    onEdit: (item: CatalogueItem) => void;
    onRetire: (item: CatalogueItem) => void;
    onPutBack: (item: CatalogueItem) => void;
};
