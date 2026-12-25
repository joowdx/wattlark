import { useState } from 'react';
import NameField from '@/components/NameField';
import { OverlayForm } from '@/components/OverlayForm';
import { useSubmitKey } from '@/hooks/useSubmitKey';
import { orderNames } from '@/lib/routes';
import type { OrderRow } from '@/types';

/** Changes the name an order's bag is found by. */
export default function NameForm({
    order,
    known = [],
}: {
    order: Pick<OrderRow, 'id' | 'name'>;
    /** The orders whose names are offered. */
    known?: OrderRow[];
}) {
    const [name, setName] = useState(order.name ?? '');
    const keyOf = useSubmitKey();
    const names = [...new Set(known.flatMap((o) => o.name ?? []))];

    return (
        <OverlayForm
            form={{
                ...orderNames.update.form(order.id),
                transform: () => {
                    const written = name.trim() || null;

                    return { submit_key: keyOf(written), name: written };
                },
            }}
            save="Save"
            saving="Saving…"
        >
            {({ errors }) => (
                <NameField
                    asks="optional"
                    value={name}
                    names={names}
                    onChange={setName}
                    error={errors.name}
                />
            )}
        </OverlayForm>
    );
}
