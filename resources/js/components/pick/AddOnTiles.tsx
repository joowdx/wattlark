import PickTiles from '@/components/pick/PickTiles';
import { tap } from '@/lib/addOns';
import type { At, Limits } from '@/lib/addOns';
import { addOnTile, refusedTile } from '@/lib/addOnTile';
import { eachHas } from '@/lib/saleLines';
import type { CounterLine } from '@/lib/saleLines';
import type { CounterItem } from '@/types';

/** A tile for each add-on that is offered, for one single item of the line or for all (024 R14). */
export default function AddOnTiles({
    line,
    at,
    limits,
    onChange,
}: {
    line: CounterLine;
    at: At;
    limits: (addOn: CounterItem) => Limits;
    /** `has` is how many each single item of the line then has. */
    onChange: (addOn: CounterItem, has: number[]) => void;
}) {
    return (
        <PickTiles
            label="Add-ons"
            several
            tiles={[
                ...line.offered.map((addOn) =>
                    addOnTile(
                        addOn,
                        eachHas(line, addOn),
                        at,
                        limits(addOn),
                        (has) => onChange(addOn, has),
                    ),
                ),
                ...line.refused.map(refusedTile),
            ]}
            onTap={(id) => {
                const addOn = line.offered.find((o) => o.id === id)!;
                onChange(
                    addOn,
                    tap(eachHas(line, addOn), at, limits(addOn)).has,
                );
            }}
        />
    );
}
