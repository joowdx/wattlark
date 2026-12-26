import { Link } from '@inertiajs/react';
import { ChevronLeft, ChevronRight, TriangleAlert } from 'lucide-react';
import type { ReactNode } from 'react';
import OwnerMark from '@/components/OwnerMark';
import { ReceiptPicture } from '@/components/ReceiptPhoto';
import ReceivedTick, { TickFailed } from '@/components/ReceivedTick';
import { VoidNote } from '@/components/SaleVoid';
import UndoPayment from '@/components/UndoPayment';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import {
    Sheet,
    SheetContent,
    SheetDescription,
    SheetHeader,
    SheetTitle,
} from '@/components/ui/sheet';
import type { PaymentChanges } from '@/hooks/usePaymentChanges';
import { PAYMENT_OFF, paidBy, withDevice } from '@/lib/labels';
import {
    dayText,
    isLate,
    timeBeside,
    timeOfDay,
    weekdayText,
} from '@/lib/time';
import type { PhotoState, Receipt, TakenPayment } from '@/types';

const NO_PHOTO: Record<PhotoState, string> = {
    none: 'No photo was taken.',
    here: 'The photo is missing.',
    waiting: 'The photo has not arrived yet.',
    missing: 'The photo is missing.',
    erased: 'The photo was erased after 90 days.',
};

/** The payments beside the open one. */
export type Steps = {
    at: number;
    of: number;
    onStep: (by: number) => void;
    /** Why the next one does not come. */
    trouble?: string | false;
};

/** Not disabled at an end: the focus would go, and the arrow keys with it. */
const STEP = 'aria-disabled:cursor-default aria-disabled:opacity-50';

/** One payment with its receipt, over the page (026 US2). */
export default function PaymentSheet({
    payment: p,
    tz,
    changes,
    steps,
    onUndone,
    onClose,
    onFocusBack,
}: {
    payment: TakenPayment;
    tz: string;
    changes: PaymentChanges;
    /** None when it was opened from its sale. */
    steps?: Steps;
    /** The page keeps its rows when it is undone, and marks it itself. */
    onUndone?: () => void;
    onClose: () => void;
    /** Puts the focus somewhere else than on what opened it. */
    onFocusBack?: () => void;
}) {
    const off = PAYMENT_OFF[p.state];
    const step = (by: number) => {
        const to = steps ? steps.at + by : -1;

        if (steps && to >= 0 && to < steps.of) {
            steps.onStep(by);
        }
    };

    return (
        <Sheet open onOpenChange={(open) => !open && onClose()}>
            <SheetContent
                className="w-full gap-0 sm:max-w-4xl"
                onKeyDown={(e) => {
                    const by = { ArrowRight: 1, ArrowLeft: -1 }[e.key];

                    // Keys in the undo form over it come here too.
                    if (by && e.currentTarget.contains(e.target as Node)) {
                        step(by);
                    }
                }}
                onCloseAutoFocus={(e) => {
                    if (onFocusBack) {
                        e.preventDefault();
                        onFocusBack();
                    }
                }}
            >
                <SheetHeader className="pr-14">
                    <SheetTitle className="flex flex-wrap items-center gap-2 text-2xl tabular-nums">
                        {p.amount.text}{' '}
                        <span className="font-normal text-muted-foreground">
                            {paidBy(p.method?.name)}
                        </span>
                        {off && (
                            <span className="text-base font-normal text-muted-foreground">
                                {p.state === 'double'
                                    ? off
                                    : `${off}, not counted`}
                            </span>
                        )}
                    </SheetTitle>
                    <SheetDescription>
                        {p.name}. {weekdayText(p.ts_ms, tz)},{' '}
                        {timeOfDay(p.ts_ms, tz, false)}
                    </SheetDescription>
                </SheetHeader>
                <div className="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-4 pb-4 sm:flex-row sm:items-start">
                    {p.photo === 'here' && p.photo_url ? (
                        <ReceiptPicture
                            key={p.id}
                            src={p.photo_url}
                            className="w-full shrink-0 rounded-lg sm:w-1/2"
                        />
                    ) : (
                        <p className="grid min-h-40 w-full shrink-0 place-items-center rounded-lg bg-white/5 p-6 text-center text-muted-foreground sm:w-1/2">
                            {p.method
                                ? NO_PHOTO[p.photo]
                                : 'Cash has no receipt.'}
                        </p>
                    )}
                    <div className="flex min-w-0 shrink-0 flex-col gap-5 sm:flex-1">
                        {p.doubts.map((doubt) => (
                            <p
                                key={doubt.text}
                                className="flex gap-2.5 rounded-lg bg-warning/15 p-3 font-semibold text-warning"
                            >
                                <TriangleAlert
                                    className="mt-0.5 size-5 shrink-0"
                                    aria-hidden="true"
                                />
                                {doubt.text}
                            </p>
                        ))}
                        <Recorded payment={p} tz={tz} />
                        {p.receipt && <ReadFrom receipt={p.receipt} />}
                        {p.undos.map((undo) => (
                            <VoidNote
                                key={undo.id}
                                info={undo}
                                asked="asked to undo the payment"
                            />
                        ))}
                        <div className="flex flex-wrap gap-2 empty:hidden">
                            {p.sale_url && (
                                <Button asChild variant="outline" size="sm">
                                    <Link href={p.sale_url}>
                                        Go to the sale
                                    </Link>
                                </Button>
                            )}
                            {p.can_undo && (
                                <UndoPayment payment={p} onUndone={onUndone} />
                            )}
                        </div>
                    </div>
                </div>
                <div className="flex flex-wrap items-center gap-3 border-t p-4">
                    {p.method ? (
                        <ReceivedField payment={p} tz={tz} changes={changes} />
                    ) : (
                        <p className="mr-auto text-sm text-muted-foreground">
                            Cash is counted when the shift closes.
                        </p>
                    )}
                    {steps && (
                        <>
                            {steps.trouble && (
                                <span
                                    role="alert"
                                    className="text-sm text-destructive"
                                >
                                    {steps.trouble}
                                </span>
                            )}
                            <span className="text-sm text-muted-foreground tabular-nums">
                                {steps.at + 1} of {steps.of}
                            </span>
                            <Button
                                variant="secondary"
                                size="sm"
                                className={STEP}
                                aria-disabled={steps.at === 0}
                                onClick={() => step(-1)}
                            >
                                <ChevronLeft />
                                Previous
                            </Button>
                            <Button
                                variant="secondary"
                                size="sm"
                                className={STEP}
                                aria-disabled={steps.at === steps.of - 1}
                                onClick={() => step(1)}
                            >
                                Next
                                <ChevronRight />
                            </Button>
                        </>
                    )}
                </div>
            </SheetContent>
        </Sheet>
    );
}

function ReceivedField({
    payment: p,
    tz,
    changes,
}: {
    payment: TakenPayment;
    tz: string;
    changes: PaymentChanges;
}) {
    return (
        <Label
            htmlFor="payment-received"
            className="mr-auto flex min-h-11 items-center gap-3 text-base"
        >
            <ReceivedTick id="payment-received" payment={p} changes={changes} />
            <span>
                Received
                <span className="mt-1 block text-sm font-normal text-muted-foreground">
                    {p.received
                        ? `${p.received.by}, ${timeBeside(p.received.ts_ms, p.ts_ms, tz)}`
                        : 'Tick it when you see it in your account'}
                </span>
                <TickFailed payment={p} changes={changes} />
            </span>
        </Label>
    );
}

function Recorded({ payment: p, tz }: { payment: TakenPayment; tz: string }) {
    const { account } = p;

    return (
        <Facts title="Recorded">
            <Fact name="Reference">{p.reference}</Fact>
            <Fact name="Number was">
                {p.ref_source === 'typed' && 'Typed'}
                {p.ref_source === 'corrected' &&
                    `Corrected, read ${p.ref_read}`}
            </Fact>
            <Fact name="Account shown">
                {account &&
                    ('number' in account
                        ? account.number
                        : `${account.bank}, ends in ${account.end}`)}
            </Fact>
            <Fact name="Method">
                {[
                    p.old_details && 'Made with old details',
                    p.deleted_method && 'Made with a deleted method',
                ]
                    .filter(Boolean)
                    .join('. ')}
            </Fact>
            <Fact name="Sold">{p.sold}</Fact>
            <Fact name="Taken by">
                {withDevice(p.by, p.device)} {p.by_owner && <OwnerMark />}
            </Fact>
            <Fact name="Arrived">
                {isLate(p.ts_ms, p.arrived_ms) &&
                    timeBeside(p.arrived_ms, p.ts_ms, tz)}
            </Fact>
            <Fact name="Time">{!p.time_certain && 'Not certain'}</Fact>
        </Facts>
    );
}

/** What was found on the receipt; it stays when the photo is erased (026 AS5-8). */
function ReadFrom({ receipt: r }: { receipt: Receipt }) {
    return (
        <Facts title="Read from the receipt">
            <Fact name="Amount">{r.amount?.text}</Fact>
            <Fact name="Date and time">{printedText(r)}</Fact>
            <Fact name="Main reference">{r.reference}</Fact>
            <Fact name="InstaPay number">
                {r.instapay ?? 'Not on the receipt'}
            </Fact>
            <Fact name="Paid to">
                {[r.account, r.account_name].filter(Boolean).join(', ')}
            </Fact>
        </Facts>
    );
}

/** `Dec 27, 2026, 10:32 AM`, of what the receipt has of it. */
function printedText({ day, time }: Receipt): string {
    // A time of the wall, so no zone changes it.
    const ms = Date.parse(`${day ?? '1970-01-01'}T${time ?? '00:00'}Z`);

    return [
        day && `${dayText(ms, 'UTC')}, ${day.slice(0, 4)}`,
        time && timeOfDay(ms, 'UTC', false),
    ]
        .filter(Boolean)
        .join(', ');
}

function Facts({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section>
            <h3 className="mb-1.5 font-bold">{title}</h3>
            <dl className="grid grid-cols-[8.5rem_minmax(0,1fr)] gap-x-3 gap-y-1.5 text-sm">
                {children}
            </dl>
        </section>
    );
}

/** One line of facts; none when there is nothing to say. */
function Fact({ name, children }: { name: string; children?: ReactNode }) {
    const said = [children].flat().some(Boolean);

    return (
        said && (
            <>
                <dt className="text-muted-foreground">{name}</dt>
                <dd className="font-semibold wrap-anywhere tabular-nums">
                    {children}
                </dd>
            </>
        )
    );
}
