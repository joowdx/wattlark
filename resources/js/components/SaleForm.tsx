import { useForm } from '@inertiajs/react';
import { useRef, useState } from 'react';
import Empty from '@/components/Empty';
import FormError from '@/components/FormError';
import NameField from '@/components/NameField';
import NewOrder from '@/components/NewOrder';
import PaymentChoice, { CASH, LATER } from '@/components/PaymentChoice';
import SaleItems from '@/components/SaleItems';
import SaleLineFields from '@/components/SaleLineFields';
import ShortSupplies from '@/components/ShortSupplies';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { useSaleLines } from '@/hooks/useSaleLines';
import type { PictureLimit } from '@/lib/linePhotos';
import { moneyText } from '@/lib/money';
import { catalogueItems, sales } from '@/lib/routes';
import type { Family } from '@/lib/variants';
import type { CounterMethod, CounterRow, Flash, OrderMade } from '@/types';

/**
 * A sale being rung up (003 AS1-2 to AS1-4, 011 AS4-1): the shop's items as cards to tap, and
 * beside them the sale with its total, the payment and, for a method that asks for one, the
 * reference (015). The server prices every line; the form sends the price it showed so a change
 * since is refused rather than charged, and the shift it showed so a sale never lands elsewhere
 * (011 AS1-5). The `submit_key` makes a retried or double-tapped send one sale: every page brings
 * a new one, but a sale keeps its own until it is stored.
 */
export default function SaleForm({
    shopId,
    shiftId,
    currency,
    items,
    families = [],
    methods,
    names,
    photoLimit,
    submitKey,
    stopped = false,
}: {
    shopId: string;
    /** The open shift the sale goes into; null for none. */
    shiftId: string | null;
    currency: string;
    /** Also the products that are not sold, for what a sale uses of them. */
    items: CounterRow[];
    /** The items with variants, whose variants are among `items` (025). */
    families?: Family[];
    methods: CounterMethod[];
    /** The customers' names of the orders in the queue. */
    names: string[];
    photoLimit: PictureLimit;
    submitKey: string;
    stopped?: boolean;
}) {
    const [key, setKey] = useState(submitKey);
    const [made, setMade] = useState<OrderMade & { owed: string | null }>();
    const total = useRef<HTMLParagraphElement>(null);
    const form = useForm({
        // `cash`, `later` or the id of a method, so that a method keeps its place when it is changed.
        pay_by: CASH,
        reference: '',
        name: '',
    });
    const sale = useSaleLines(items, families);
    const alone = sale.forSale.filter(({ sold = 'alone' }) => sold === 'alone');
    const lack =
        sale.shortage ?? (sale.missing && `${sale.missing} needs a photo`);
    const { data, processing } = form;
    const errors: Partial<Record<string, string>> = form.errors;
    // Without an order there is nothing to find the money by later (014 AS8-2).
    const payBy =
        data.pay_by === LATER && !sale.makesOrder ? CASH : data.pay_by;
    const method = methods.find((m) => m.id === payBy);
    const removeLine = (key: number) => {
        sale.remove(key);
        // The button that was pressed is gone, so the keyboard goes on from the total.
        total.current?.focus();
    };
    const undo = () => {
        sale.undo();
        total.current?.focus();
    };

    form.transform((d) => ({
        shift_id: shiftId,
        submit_key: key,
        payment: method ? 'method' : payBy,
        version_id: method?.version_id ?? null,
        reference: method?.asks_reference ? d.reference : null,
        name: (sale.asksName !== 'no' && d.name.trim()) || null,
        ...sale.sent(),
    }));

    const submit = (e: React.FormEvent) => {
        e.preventDefault();
        form.post(sales.store.url(shopId), {
            preserveScroll: true,
            onError: sale.refusePhotos,
            onSuccess: (page) => {
                setKey(page.props.submit_key as string);
                form.reset();
                sale.clear();
                // The button is off now, so the keyboard goes on from here once the order is closed.
                total.current?.focus();
                const { order } = page.flash as Flash;
                const owed =
                    payBy === LATER
                        ? moneyText(sale.totalMinor, currency)
                        : null;
                setMade(order && { ...order, owed });
            },
        });
    };

    if (alone.length === 0) {
        return (
            <Empty
                action={{
                    href: catalogueItems.index.url(shopId),
                    label: 'Open the price list',
                }}
            >
                No items to sell yet. Add them to the price list first.
            </Empty>
        );
    }

    return (
        <>
            <form
                onSubmit={submit}
                className="grid grid-cols-1 items-start gap-4 min-[821px]:grid-cols-[minmax(0,1fr)_20.625rem] wide:grid-cols-[minmax(0,1fr)_23.25rem]"
                aria-label="New sale"
            >
                {/* The search starts anew with the next sale. */}
                <SaleItems
                    key={key}
                    items={alone}
                    families={families}
                    currency={currency}
                    left={sale.leftOf}
                    picked={sale.count}
                    canAdd={sale.canAdd}
                    onPick={sale.add}
                />
                {/* On a phone this box is only its parts, so that the total can stay in view. Beside the
                    items it scrolls by itself: what sticks and is higher than the window has an end
                    that nobody can reach. */}
                <div className="min-[821px]:sticky min-[821px]:top-4 min-[821px]:flex min-[821px]:max-h-[calc(100dvh-2rem)] min-[821px]:flex-col min-[821px]:overflow-y-auto min-[821px]:rounded-[10px] min-[821px]:bg-[#1c1c1c] min-[821px]:p-4.5 phone:contents">
                    <div className="flex flex-col gap-3 phone:rounded-[10px] phone:bg-[#1c1c1c] phone:p-4">
                        {sale.lines.length === 0 ? (
                            <p className="py-2 text-muted-foreground">
                                Pick an item to start.
                            </p>
                        ) : (
                            <ul
                                aria-label="This sale"
                                className="flex flex-col gap-3"
                            >
                                {sale.lines.map((line, i) => (
                                    <SaleLineFields
                                        key={line.key}
                                        shopId={shopId}
                                        line={line}
                                        items={sale.forSale}
                                        families={families}
                                        currency={currency}
                                        error={(...field) =>
                                            errors[
                                                ['lines', i, ...field].join('.')
                                            ]
                                        }
                                        addOnErrors={errorsUnder(
                                            errors,
                                            `lines.${i}.add_ons.`,
                                        )}
                                        photoLimit={photoLimit}
                                        hasMore={sale.hasMore(line)}
                                        canPick={(at, product) =>
                                            sale.canPick(line, at, product)
                                        }
                                        onTake={sale.take}
                                        onQuantity={(quantity) =>
                                            sale.setQuantity(line, quantity)
                                        }
                                        onQuantityDone={() => sale.settle(line)}
                                        onTakeOff={(at) =>
                                            sale.takeOff(line, at)
                                        }
                                        onPick={(at, product) =>
                                            sale.pick(line, at, product)
                                        }
                                        left={sale.leftOf}
                                        canBecome={(variant) =>
                                            sale.canBecome(line, variant)
                                        }
                                        onVariant={(variant) =>
                                            sale.changeVariant(line, variant)
                                        }
                                        onErase={sale.erase}
                                        addOnLimits={(addOn) =>
                                            sale.addOnLimits(line, addOn)
                                        }
                                        onAddOn={(addOn, has) =>
                                            sale.setAddOn(line, addOn, has)
                                        }
                                        onRemove={() => removeLine(line.key)}
                                    />
                                ))}
                            </ul>
                        )}
                        {errors.lines && (
                            <p
                                className="text-sm font-semibold text-destructive"
                                role="alert"
                            >
                                {errors.lines}
                            </p>
                        )}
                        {sale.asksName !== 'no' && (
                            <NameField
                                asks={sale.asksName}
                                value={data.name}
                                names={names}
                                onChange={(name) => form.setData('name', name)}
                                error={errors.name}
                            />
                        )}
                        <PaymentChoice
                            methods={methods}
                            later={sale.makesOrder}
                            payBy={payBy}
                            onPayBy={(v) => form.setData('pay_by', v)}
                            reference={data.reference}
                            onReference={(v) => form.setData('reference', v)}
                            totalMinor={sale.totalMinor}
                            errors={errors}
                        />
                        <FormError errors={errors} />
                    </div>
                    <div className="min-[821px]:contents phone:sticky phone:bottom-2 phone:z-10 phone:flex phone:flex-wrap phone:items-center phone:justify-between phone:gap-4 phone:rounded-[10px] phone:bg-accent phone:py-2.5 phone:pr-2.5 phone:pl-4 phone:shadow-[0_8px_28px_rgba(0,0,0,.6)]">
                        {sale.removed && (
                            <Alert
                                role="status"
                                className="py-1 pr-1 min-[821px]:mt-3 min-[821px]:bg-accent"
                            >
                                <AlertDescription className="flex items-center justify-between gap-3 text-foreground">
                                    <span className="font-semibold wrap-anywhere">
                                        {sale.removed}
                                    </span>
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="sm"
                                        className="text-primary"
                                        onClick={undo}
                                    >
                                        Undo
                                    </Button>
                                </AlertDescription>
                            </Alert>
                        )}
                        <p
                            aria-live="polite"
                            className="w-full text-sm font-semibold wrap-anywhere empty:sr-only min-[821px]:mt-3"
                        >
                            {lack && (
                                <span className="text-warning">{lack}</span>
                            )}
                        </p>
                        <ShortSupplies
                            short={sale.short}
                            className="min-[821px]:order-first min-[821px]:mb-3"
                        />
                        <p
                            ref={total}
                            tabIndex={-1}
                            role="status"
                            className="outline-none min-[821px]:order-first min-[821px]:mb-3"
                        >
                            <span className="block text-sm text-muted-foreground">
                                Total
                            </span>
                            <strong className="block text-[2.625rem] leading-[1.1] font-bold tracking-[-.05em] tabular-nums phone:text-2xl">
                                {moneyText(sale.totalMinor, currency)}
                            </strong>
                        </p>
                        <Button
                            type="submit"
                            className="min-[821px]:mt-3 min-[821px]:w-full"
                            disabled={
                                processing ||
                                stopped ||
                                sale.lines.length === 0 ||
                                !sale.picked ||
                                lack !== null ||
                                sale.adding ||
                                !(method || payBy === CASH || payBy === LATER)
                            }
                            aria-busy={processing || undefined}
                        >
                            {processing ? 'Recording…' : recordText(payBy)}
                        </Button>
                    </div>
                </div>
            </form>
            {made && (
                <NewOrder
                    shopId={shopId}
                    order={made}
                    owed={made.owed}
                    onClose={() => setMade(undefined)}
                />
            )}
        </>
    );
}

/** What the server said about the fields whose names start with `field`, each once. */
const errorsUnder = (
    errors: Partial<Record<string, string>>,
    field: string,
) => [
    ...new Set(
        Object.entries(errors).flatMap(([name, said]) =>
            name.startsWith(field) && said ? [said] : [],
        ),
    ),
];

const recordText = (payBy: string) =>
    payBy === LATER ? 'Record, not paid' : 'Record sale';
