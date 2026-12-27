import { useEffect, useRef, useState } from 'react';
import AddOnsTaken from '@/components/AddOnsTaken';
import FormOverlay from '@/components/FormOverlay';
import {
    OverlayBody,
    OverlayDone,
    OverlayForm,
} from '@/components/OverlayForm';
import PaymentChoice, { CASH, LATER } from '@/components/PaymentChoice';
import Picture from '@/components/Picture';
import PlaceNumber from '@/components/PlaceNumber';
import ShortSupplies from '@/components/ShortSupplies';
import ExtraTiles from '@/components/pick/ExtraTiles';
import ForWhich from '@/components/pick/ForWhich';
import PickDialog from '@/components/pick/PickDialog';
import { Button } from '@/components/ui/button';
import { useOpener } from '@/hooks/useOpener';
import { useSubmitKey } from '@/hooks/useSubmitKey';
import { extendedBy, newWith, shortFor } from '@/lib/addLater';
import type { Extended, NewAddOns, Picks } from '@/lib/addLater';
import type { At } from '@/lib/addOns';
import { costMinor } from '@/lib/addOns';
import { moneyText } from '@/lib/money';
import type { OnSale } from '@/lib/offers';
import { orderAdditions } from '@/lib/routes';
import { intoShift, otherShifts } from '@/lib/till';
import type { ShortSupply } from '@/lib/unitsLeft';
import type { OrderRow, Till } from '@/types';

/**
 * Adds to an order in the queue: the new add-ons are picked, and then only they are paid (024 US8).
 * It is over the order, which has them once they are saved.
 */
export default function AddToOrder({
    order,
    single,
    onSale,
    till,
    currency,
    onClose,
}: {
    order: OrderRow;
    /** The key of the single item it was opened from. */
    single: string;
    onSale: OnSale;
    till: Till;
    currency: string;
    onClose: () => void;
}) {
    const [picks, setPicks] = useState<Picks>({});
    const [paying, setPaying] = useState(false);
    const [picked, setPicked] = useState<At>();
    const onFocusBack = useFocusBack();
    const of = extendedBy(order, single, onSale);
    const title = `Add to order ${order.number}`;
    const gone = whyNot(order);

    const isGone = of?.out.some((i) => of.singles[i].key === single);

    if (gone || !of || isGone) {
        return (
            <FormOverlay
                title={title}
                onClose={onClose}
                onFocusBack={onFocusBack}
            >
                <OverlayBody>
                    <p role="alert">
                        {gone ??
                            (isGone
                                ? 'This was already released.'
                                : 'This is not in the order any more.')}
                    </p>
                </OverlayBody>
                <OverlayDone label="Close" />
            </FormOverlay>
        );
    }

    const added = newWith(of, picks);
    const minor = costMinor(
        added.flatMap(({ taken }) =>
            taken.map(({ item, quantity }) => ({
                quantity,
                price_minor: item.price.minor,
            })),
        ),
    );

    if (paying) {
        return (
            <FormOverlay
                title={title}
                onClose={onClose}
                onFocusBack={onFocusBack}
            >
                <PayNew
                    orderId={order.id}
                    of={of}
                    added={added}
                    minor={minor}
                    short={shortFor(added, onSale)}
                    till={till}
                    currency={currency}
                    onBack={() => setPaying(false)}
                />
            </FormOverlay>
        );
    }

    const count = of.singles.length;
    const at = picked ?? of.singles.findIndex(({ key }) => key === single);

    return (
        <PickDialog
            open
            onOpenChange={onClose}
            onFocusBack={onFocusBack}
            of={of}
            title="Add-ons"
            about={of.name}
            foot={
                <>
                    <p aria-live="polite">
                        <span className="block text-sm text-muted-foreground">
                            New add-ons
                        </span>
                        <strong className="text-xl font-bold tabular-nums">
                            {moneyText(minor, currency)}
                        </strong>
                    </p>
                    <Button
                        type="button"
                        className="min-w-32"
                        disabled={added.length === 0}
                        onClick={() => setPaying(true)}
                    >
                        Go on
                    </Button>
                </>
            }
        >
            {count - of.out.length > 1 && (
                <ForWhich
                    name={of.name}
                    count={count}
                    at={at}
                    out={of.out}
                    onAt={setPicked}
                />
            )}
            <ExtraTiles of={of} at={at} picks={picks} onPick={setPicks} />
        </PickDialog>
    );
}

/** Only what is new, what it costs and how it is paid (024 AS8-3). */
function PayNew({
    orderId,
    of,
    added,
    minor,
    short,
    till: { open_shift, methods },
    currency,
    onBack,
}: {
    orderId: string;
    of: Extended;
    added: NewAddOns[];
    minor: number;
    short: ShortSupply[];
    till: Till;
    currency: string;
    onBack: () => void;
}) {
    const [payBy, setPayBy] = useState(CASH);
    const [reference, setReference] = useState('');
    const keyOf = useSubmitKey();
    const method = methods.find((m) => m.id === payBy);
    const total = moneyText(minor, currency);

    return (
        <OverlayForm
            form={{
                ...orderAdditions.store.form(orderId),
                transform: () => {
                    const addition = {
                        shift_id: open_shift?.id ?? null,
                        payment: method ? 'method' : payBy,
                        version_id: method?.version_id ?? null,
                        reference: method?.asks_reference ? reference : null,
                        add_ons: added.flatMap(({ single, taken }) =>
                            taken.map(({ item, quantity }) => ({
                                line: single.line,
                                piece: single.piece,
                                item_id: item.id,
                                quantity,
                                shown_minor: item.price.minor,
                            })),
                        ),
                    };

                    return { ...addition, submit_key: keyOf(addition) };
                },
            }}
            save={payBy === LATER ? 'Add, pay later' : `Take ${total}`}
            saving="Saving…"
            unchanged={
                added.length === 0 ||
                (![CASH, LATER].includes(payBy) && !method)
            }
            back={{ label: 'Back', onClick: onBack }}
        >
            {({ errors }) => (
                <>
                    <ShortSupplies short={short} />
                    <div>
                        <p className="text-sm text-muted-foreground">Total</p>
                        <p className="text-[2.625rem] leading-[1.1] font-bold tracking-[-.05em] tabular-nums">
                            {total}
                        </p>
                        <p className="mt-1 text-muted-foreground">
                            {intoShift(open_shift)} {otherShifts(open_shift)}
                        </p>
                    </div>
                    <div className="flex flex-col gap-2">
                        <div className="flex items-center gap-2.5">
                            <Picture
                                kind={of.kind}
                                icon={of.icon}
                                colour={of.colour}
                                size={42}
                            />
                            <span className="min-w-0 flex-1 font-semibold wrap-anywhere">
                                {of.name}
                            </span>
                        </div>
                        <ul
                            aria-label="New add-ons"
                            className="flex flex-col gap-3 pl-5"
                        >
                            {added.map(({ at, single, taken }) => (
                                <li
                                    key={single.key}
                                    className="flex items-start gap-2"
                                >
                                    {of.singles.length > 1 && (
                                        <PlaceNumber at={at} />
                                    )}
                                    <div className="flex min-w-0 flex-1 flex-col gap-1.5">
                                        <AddOnsTaken
                                            taken={taken}
                                            currency={currency}
                                        />
                                    </div>
                                </li>
                            ))}
                        </ul>
                    </div>
                    {/* The overlay asks before a choice is thrown away. */}
                    <input type="hidden" name="payment" value={payBy} />
                    <PaymentChoice
                        methods={methods}
                        later
                        payBy={payBy}
                        onPayBy={setPayBy}
                        reference={reference}
                        onReference={setReference}
                        totalMinor={minor}
                        errors={errors}
                    />
                </>
            )}
        </OverlayForm>
    );
}

/** Another device can have released or voided it while this was open. */
function whyNot(order: OrderRow): string | null {
    if (order.void === 'voided') {
        return 'The sale of this order was voided.';
    }

    return order.released ? 'This order was already released.' : null;
}

/** Back to the button that opened it, but not while one of its steps makes way for the other. */
function useFocusBack(): () => void {
    const focusOpener = useOpener();
    const open = useRef(true);

    useEffect(() => {
        open.current = true;

        return () => {
            open.current = false;
        };
    }, []);

    return () => {
        if (!open.current) {
            focusOpener();
        }
    };
}
