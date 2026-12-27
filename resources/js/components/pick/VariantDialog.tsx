import type { ReactNode } from 'react';
import PickDialog from '@/components/pick/PickDialog';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { asVariant, pickedItem, priceRange } from '@/lib/families';
import { moneyText } from '@/lib/money';
import { onHand, tooFew } from '@/lib/unitsLeft';
import { cn } from '@/lib/utils';
import { valueTiles } from '@/lib/variants';
import type { Family, Picked, ValueTile } from '@/lib/variants';
import type { CounterItem } from '@/types';

const TILE =
    'h-auto min-h-20 w-full flex-col items-start justify-center gap-0.5 rounded-lg bg-white/10 px-4 py-3 text-left whitespace-normal hover:bg-white/15 hover:text-foreground disabled:opacity-100 data-[state=on]:bg-white/10 data-[state=on]:ring-3 data-[state=on]:ring-primary data-[state=on]:ring-inset phone:px-3';

/** What a variant is picked in: a large tile for each value of each option (025 AS2-2, AS2-3). */
export default function VariantDialog({
    trigger,
    open,
    onOpenChange,
    family,
    variants,
    picked,
    currency,
    left,
    fits,
    onTap,
    foot,
}: {
    trigger: ReactNode;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    family: Family;
    /** Those that are sold. */
    variants: CounterItem[];
    picked: Picked;
    currency: string;
    /** What the sale leaves of it, as on the cards; null for what has no units to count. */
    left: (variant: CounterItem) => number | null;
    /** Whether the sale leaves enough of `variant`. */
    fits: (variant: CounterItem) => boolean;
    /** With what is then picked. */
    onTap: (picked: Picked) => void;
    foot?: ReactNode;
}) {
    const { options } = family;
    const several = options.length > 1;
    const rows = variants.map(asVariant);
    const withValue = (at: number, id: string | null) =>
        options.map((_, i) => (i === at ? id : (picked[i] ?? null)));
    /** The one that a tap on `tile` completes; none while more is to be picked. */
    const variantOf = (at: number, tile: ValueTile) =>
        pickedItem(variants, withValue(at, tile.value.id));
    const reason = (at: number, tile: ValueTile) => {
        if (tile.why) {
            return whyNot(tile);
        }

        const variant = variantOf(at, tile);

        return variant && !fits(variant) ? tooFew(tile) : undefined;
    };
    const unitsOf = (at: number, tile: ValueTile) => {
        const variant = variantOf(at, tile);

        return variant ? left(variant) : null;
    };

    return (
        <PickDialog
            trigger={trigger}
            open={open}
            onOpenChange={onOpenChange}
            of={variants[0]}
            title={family.name}
            about={several ? priceRange(variants) : options[0].name}
            foot={foot}
        >
            {valueTiles(options, rows, picked).map((tiles, at) => (
                <section key={options[at].id}>
                    {several && (
                        <h3 className="mb-2.5 font-semibold wrap-anywhere">
                            {options[at].name}
                        </h3>
                    )}
                    <ToggleGroup
                        type="single"
                        spacing={3}
                        aria-label={options[at].name}
                        value={picked[at] ?? ''}
                        // A second tap lets go of it, for what does not go with it.
                        onValueChange={(id) =>
                            onTap(
                                withValue(
                                    at,
                                    id || (several ? null : picked[at]!),
                                ),
                            )
                        }
                        className={cn(
                            'grid w-full',
                            tiles.length % 3 === 0
                                ? 'grid-cols-3'
                                : 'grid-cols-2',
                        )}
                    >
                        {tiles.map((tile) => (
                            <Value
                                key={tile.value.id}
                                tile={tile}
                                left={unitsOf(at, tile)}
                                off={reason(at, tile)}
                                currency={currency}
                            />
                        ))}
                    </ToggleGroup>
                </section>
            ))}
        </PickDialog>
    );
}

/** A value with the lowest price it can have, or the price and the units once only it is missing. */
function Value({
    tile: { value, price_minor, exact },
    left,
    off,
    currency,
}: {
    tile: ValueTile;
    /** The units of its variant that the sale leaves. */
    left: number | null;
    /** Why it cannot be tapped. */
    off: string | undefined;
    currency: string;
}) {
    const units = exact && !off ? onHand({ on_hand: left }) : [];

    return (
        <ToggleGroupItem
            value={value.id}
            disabled={off !== undefined}
            className={TILE}
        >
            <span
                className={cn(
                    'text-lg leading-tight font-bold wrap-anywhere',
                    off && 'text-muted-foreground',
                )}
            >
                {value.name}
            </span>
            {price_minor !== null && (
                <span
                    className={
                        exact && !off
                            ? 'font-semibold'
                            : 'font-normal text-muted-foreground'
                    }
                >
                    {!exact && 'from '}
                    {moneyText(price_minor, currency)}
                </span>
            )}
            {units.map((said) => (
                <span key={said} className="font-normal text-muted-foreground">
                    {said}
                </span>
            ))}
            {off && <span className="font-semibold text-warning">{off}</span>}
        </ToggleGroupItem>
    );
}

const whyNot = ({ why, not_with }: ValueTile): string =>
    why === 'not_with'
        ? `Not with ${not_with.join(', ')}`
        : why === 'none_on_hand'
          ? 'None on hand'
          : 'Not sold now';
