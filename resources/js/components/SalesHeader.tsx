import type { ComponentProps } from 'react';
import SalesTabs from '@/components/SalesTabs';
import type { SalesPage } from '@/components/SalesTabs';
import TabbedHeader from '@/components/TabbedHeader';

/** The top of every page of Sales, also of one that is opened from a tab's page. */
export default function SalesHeader({
    current,
    ...header
}: { current: SalesPage } & Omit<
    ComponentProps<typeof TabbedHeader>,
    'label' | 'children'
>) {
    return (
        <TabbedHeader label="Sales" {...header}>
            <SalesTabs current={current} />
        </TabbedHeader>
    );
}
