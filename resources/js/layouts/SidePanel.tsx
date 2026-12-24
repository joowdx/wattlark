import MachineList from '@/layouts/MachineList';
import SectionNav, { salesAlerts } from '@/layouts/SectionNav';
import ShopSwitcher from '@/layouts/ShopSwitcher';
import type { Section } from '@/lib/nav';
import type { SharedProps } from '@/types';

/**
 * The shop, the sections and every machine. Between a phone and a wide window it narrows to
 * its pictures; on a phone only the sections stay, as the row at the bottom.
 */
export default function SidePanel({
    shared,
    section,
}: {
    shared: SharedProps;
    section: Section;
}) {
    const { shops, currentShop, frame } = shared;

    return (
        <aside
            aria-label="Shop"
            className="flex min-h-0 flex-col gap-2 phone:contents"
        >
            <div className="rounded-[10px] bg-card phone:contents">
                <ShopSwitcher
                    shops={shops}
                    currentId={currentShop?.id ?? null}
                    section={section}
                />
                {currentShop && (
                    <SectionNav
                        shopId={currentShop.id}
                        section={section}
                        alerts={salesAlerts(shared)}
                    />
                )}
            </div>
            <div className="flex min-h-0 flex-1 flex-col rounded-[10px] bg-card phone:hidden">
                {currentShop && frame && (
                    <MachineList shop={currentShop} frame={frame} />
                )}
            </div>
        </aside>
    );
}
