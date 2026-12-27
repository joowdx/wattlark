import { useState } from 'react';
import FormOverlay from '@/components/FormOverlay';
import { OverlayForm } from '@/components/OverlayForm';
import { useMove } from '@/hooks/useMove';
import { kindOrders } from '@/lib/routes';
import type { ItemKind } from '@/types';

/** The kinds as the buttons on Sale name them. */
const NAMES: Record<ItemKind, string> = {
    washer: 'Wash',
    dryer: 'Dry',
    package: 'Packages',
    service: 'Services',
    product: 'Products',
};

/** In which order the shop's items are on Sale, at the Counter and in Prices (028 US6). */
export default function KindOrder({
    shopId,
    kinds: saved,
    onClose,
}: {
    shopId: string;
    kinds: ItemKind[];
    onClose: () => void;
}) {
    const [kinds, setKinds] = useState(saved);
    const { buttons, heard } = useMove(
        kinds,
        (kind) => kind,
        (kind) => NAMES[kind],
        setKinds,
    );

    return (
        <FormOverlay title="Order on Sale" onClose={onClose}>
            <OverlayForm
                form={{
                    ...kindOrders.update.form(shopId),
                    transform: () => ({ kinds }),
                }}
                save="Save"
                saving="Saving…"
            >
                {() => (
                    <>
                        <p>
                            The order of the buttons and the items on Sale and
                            at the Counter.
                        </p>
                        {heard}
                        <ol className="flex flex-col">
                            {kinds.map((kind, i) => (
                                <li
                                    key={kind}
                                    className="flex min-h-14 items-center gap-2 border-b last:border-b-0"
                                >
                                    <input
                                        type="hidden"
                                        name="kinds"
                                        value={kind}
                                    />
                                    <span className="flex-1 font-semibold">
                                        {NAMES[kind]}
                                    </span>
                                    {buttons(i)}
                                </li>
                            ))}
                        </ol>
                    </>
                )}
            </OverlayForm>
        </FormOverlay>
    );
}
