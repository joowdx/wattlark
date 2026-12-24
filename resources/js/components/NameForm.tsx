import { useState } from 'react';
import NameField from '@/components/NameField';
import { OverlayForm } from '@/components/OverlayForm';
import { orderNames } from '@/lib/routes';
import { newKey } from '@/lib/submitKey';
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
    const [submitKey] = useState(newKey);
    const names = [...new Set(known.flatMap((o) => o.name ?? []))];

    return (
        <OverlayForm
            form={{
                ...orderNames.update.form(order.id),
                transform: () => ({
                    submit_key: submitKey,
                    name: name.trim() || null,
                }),
            }}
            save="Save"
            saving="Saving…"
        >
            {({ errors }) => (
                <NameField
                    value={name}
                    names={names}
                    onChange={setName}
                    error={errors.name}
                />
            )}
        </OverlayForm>
    );
}
