import { Minus, Plus, Trash2 } from 'lucide-react';
import ItemPhotos from '@/components/ItemPhotos';
import { PickedContents } from '@/components/PackageContents';
import Picture from '@/components/Picture';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import type { CounterLine } from '@/hooks/useSaleLines';
import type { PictureLimit, Taken } from '@/lib/linePhotos';
import { times } from '@/lib/packages';
import type { CounterItem } from '@/types';

const ROUND = 'rounded-full bg-[#383838] hover:bg-[#4a4a4a]';

/** A line of the sale being rung up: what it is, how many, and what the server said about it. */
export default function SaleLineFields({
    shopId,
    line,
    items,
    amount,
    error,
    photoLimit,
    hasMore,
    canPick,
    onQuantity,
    onQuantityDone,
    onTakeOff,
    onPick,
    onTake,
    onRemove,
}: {
    shopId: string;
    line: CounterLine;
    /** What the shop sells, for what is in a package. */
    items: CounterItem[];
    amount: string;
    /** What the server said about the line, or about a field in it. */
    error: (...field: (string | number)[]) => string | undefined;
    photoLimit: PictureLimit;
    /** One more of it can be sold. */
    hasMore: boolean;
    /** There is enough of `product` for the choice at `at`. */
    canPick: (at: number, product: string) => boolean;
    onQuantity: (quantity: string) => void;
    /** The quantity is typed. */
    onQuantityDone: () => void;
    /** Takes off the one at a place in the line. */
    onTakeOff: (at: number) => void;
    /** `product` is picked in the choice at `at`, counted among the choices. */
    onPick: (at: number, product: string) => void;
    /** Changes what is taken for one of its single items. */
    onTake: (piece: string, to: (taken: Taken) => Taken) => void;
    onRemove: () => void;
}) {
    const id = `line-${line.key}`;
    const { item } = line;
    const name = item?.name ?? 'Item no longer sold';
    const quantityError = error('quantity');

    return (
        <li className="flex flex-col gap-2">
            <div className="flex flex-wrap items-start gap-2.5">
                {item && (
                    <Picture
                        kind={item.kind}
                        icon={item.icon}
                        colour={item.colour}
                        size={44}
                        className="tablet:hidden"
                    />
                )}
                <div className="min-w-20 flex-1">
                    <p className="font-bold wrap-anywhere">{name}</p>
                    <p className="text-sm text-muted-foreground tabular-nums">
                        {amount}
                    </p>
                </div>
                <QuantityField
                    id={`${id}-quantity`}
                    itemName={name}
                    value={line.quantity}
                    onChange={onQuantity}
                    onDone={onQuantityDone}
                    onLess={() => onTakeOff(line.count - 1)}
                    onRemove={onRemove}
                    hasMore={hasMore}
                    invalid={quantityError !== undefined}
                />
            </div>
            {/* All that is under a line has this one indent (024 AS7-11). */}
            <div className="flex flex-col gap-2 pl-5 empty:hidden">
                {item?.parts && (
                    <PickedContents
                        of={item}
                        parts={item.parts}
                        picks={line.picks}
                        items={items}
                        canPick={canPick}
                        onPick={onPick}
                    />
                )}
                {line.askers.map(({ item, pieces, part }) => {
                    const at = part === null ? [] : ['parts', part];

                    return (
                        <div key={item.id} className="flex flex-col gap-1">
                            {part !== null && (
                                <p className="text-sm font-semibold wrap-anywhere">
                                    {pieces.length > 1
                                        ? times(pieces.length, item.name)
                                        : item.name}
                                </p>
                            )}
                            <ItemPhotos
                                shopId={shopId}
                                id={`${id}-photos`}
                                name={item.name}
                                within={part === null ? undefined : name}
                                asks={item.asks_photo}
                                pieces={pieces}
                                limit={photoLimit}
                                error={error(...at) ?? error(...at, 'photos')}
                                onTake={onTake}
                                onRemove={part === null ? onTakeOff : undefined}
                            />
                        </div>
                    );
                })}
            </div>
            {[error('item_id'), error('parts'), quantityError].map(
                (message, i) =>
                    message && (
                        <p
                            key={i}
                            id={i === 2 ? `${id}-quantity-error` : undefined}
                            className="text-sm font-semibold text-destructive"
                            role="alert"
                        >
                            {message}
                        </p>
                    ),
            )}
        </li>
    );
}

/** How many, by typing or one at a time; one less than one takes the item out of the sale. */
export function QuantityField({
    id,
    itemName,
    value,
    onChange,
    onDone,
    onLess,
    onRemove,
    hasMore,
    invalid,
}: {
    id: string;
    itemName: string;
    value: string;
    onChange: (value: string) => void;
    /** Called when the typing is over. */
    onDone: () => void;
    onLess: () => void;
    onRemove: () => void;
    hasMore: boolean;
    invalid: boolean;
}) {
    const n = Number.parseInt(value, 10) || 0;

    return (
        <div className="flex shrink-0 items-center gap-1">
            <Button
                type="button"
                variant="ghost"
                size="icon"
                className={ROUND}
                aria-label={n <= 1 ? `Remove ${itemName}` : 'One less'}
                onClick={() => (n <= 1 ? onRemove() : onLess())}
            >
                {n <= 1 ? <Trash2 /> : <Minus />}
            </Button>
            <Input
                id={id}
                inputMode="numeric"
                autoComplete="off"
                className="w-11 px-1 text-center font-bold tabular-nums"
                aria-label="Quantity"
                value={value}
                aria-invalid={invalid || undefined}
                aria-describedby={invalid ? `${id}-error` : undefined}
                onChange={(e) => onChange(e.target.value)}
                onBlur={onDone}
            />
            <Button
                type="button"
                variant="ghost"
                size="icon"
                className={ROUND}
                aria-label="One more"
                disabled={!hasMore}
                onClick={() => onChange(String(n + 1))}
            >
                <Plus />
            </Button>
        </div>
    );
}
