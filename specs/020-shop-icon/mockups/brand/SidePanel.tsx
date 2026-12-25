import MachineList from '@/layouts/MachineList';
import SectionNav, { salesAlerts } from '@/layouts/SectionNav';
import ShopSwitcher from '@/layouts/ShopSwitcher';
import type { Section } from '@/lib/nav';
import type { SharedProps } from '@/types';
import { MadeWith, useLook } from './look';

/** The site's side panel; new is Wattlark's mark and name at the bottom once the shop has an icon. */
export default function SidePanel({ shared, section }: { shared: SharedProps; section: Section }) {
    const { shops, currentShop, frame } = shared;
    const { icons, brand } = useLook();

    return (
        <aside aria-label="Shop" className="flex min-h-0 flex-col gap-2 phone:contents">
            <div className="rounded-[10px] bg-card phone:contents">
                <ShopSwitcher shops={shops} currentId={currentShop?.id ?? null} section={section} />
                <SectionNav shopId={currentShop!.id} section={section} alerts={salesAlerts(shared)} />
            </div>
            <div className="flex min-h-0 flex-1 flex-col rounded-[10px] bg-card phone:hidden">
                <MachineList shop={currentShop!} frame={frame!} />
                {brand && icons[currentShop!.id] && (
                    <MadeWith className="px-4.5 py-3 tablet:justify-center tablet:px-0" nameClass="tablet:sr-only" />
                )}
            </div>
        </aside>
    );
}
