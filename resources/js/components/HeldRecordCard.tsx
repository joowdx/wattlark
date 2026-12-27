import { Link, useForm, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import Initial from '@/components/Initial';
import LateTimes from '@/components/LateTimes';
import { SoldContents } from '@/components/PackageContents';
import Row from '@/components/Row';
import SaleMarks from '@/components/SaleMarks';
import { DayTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { NO_PHOTO, WRITE_OFF_REASONS, paidBy } from '@/lib/labels';
import { orderText } from '@/lib/queue';
import { plainStepText } from '@/lib/queueSteps';
import {
    heldDecisions,
    noShiftSales,
    orders,
    paymentPhotos,
    shifts,
} from '@/lib/routes';
import type {
    HeldContent,
    HeldAddOn,
    HeldOrder,
    HeldPhotos,
    HeldRecordRow,
    PhotoChange,
    RecordKind,
    SalePayment,
    SaleRef,
    SharedProps,
    WrongParts,
} from '@/types';

const link = 'underline underline-offset-4';

const STOCK = {
    stock_in: 'Delivery',
    write_off: 'Write-off',
    count: 'Stock count',
} as const;

const KINDS: Record<RecordKind, string> = {
    shift_open: 'Shift opening',
    shift_close: 'Shift closing',
    sale: 'Sale',
    void_request: 'Void request',
    stock: 'Stock',
    queue: 'Queue step',
    payment: 'Payment',
    payment_undo: 'Undo of a payment',
    photos: 'Photo',
};

/** The word for the record others belong to. */
function parent(kind: RecordKind | null) {
    switch (kind) {
        case 'shift_open':
            return 'shift';
        case 'payment':
            return 'payment';
        case 'queue':
            return 'step';
        default:
            return 'sale';
    }
}

/** Problems the owner can see and still accept the record with. */
const CAN_ACCEPT_ANYWAY = [
    'reference_used',
    'unknown_price',
    'unknown_parts',
    'photo_needed',
    'name_needed',
];

function title({ kind, content }: HeldRecordRow): string {
    if (content?.type === 'sale') {
        return `Sale of ${content.total.text}`;
    }

    if (content?.type === 'payment') {
        return `Payment of ${content.amount.text}`;
    }

    if (content?.type === 'stock') {
        return STOCK[content.kind];
    }

    return kind ? KINDS[kind] : 'Unreadable record';
}

function SaleLink({ to, children }: { to: SaleRef; children: ReactNode }) {
    const shopId = usePage<SharedProps>().props.currentShop!.id;
    const href = to.shift_id
        ? shifts.show.url(to.shift_id)
        : noShiftSales.show.url(shopId, to.date);

    return (
        <Link href={href} className={link}>
            {children}
        </Link>
    );
}

/** Why it waits, in the words of contracts/owner-web.md. */
function Reason({
    record,
    decided,
}: {
    record: HeldRecordRow;
    decided: boolean;
}): ReactNode {
    const who = record.attendant ?? 'Someone';

    switch (record.reason) {
        case 'made_after_revoke':
            return 'Made after this device was revoked';
        case 'made_after_disable':
            return `Made after ${who} was disabled`;
        case 'unknown_sign_in':
            return `${who} never signed in on this device`;
        case 'reference_used':
            return (
                <>
                    This reference is already on{' '}
                    {record.clash ? (
                        <SaleLink to={record.clash}>another sale</SaleLink>
                    ) : (
                        'another sale'
                    )}
                </>
            );
        case 'unknown_price':
            return record.wrong_price
                ? `${record.wrong_price.item} never had the price ${record.wrong_price.price.text}`
                : 'An item never had this price';
        case 'unknown_parts':
            return partsReason(record.wrong_parts);
        case 'shift_already_closed':
            return 'This shift is already closed';
        case 'void_live':
            return record.kind === 'payment_undo'
                ? 'Undoing this payment was already asked for'
                : 'This sale already has a void request';
        case 'not_paid':
            return record.content?.type === 'queue' && record.content.order
                ? `${record.content.order.number} is not paid.`
                : 'This order is not paid.';
        case 'waits_for_held': {
            const { belongs_to } = record;
            const what = parent(belongs_to?.kind ?? null);

            return (
                <>
                    Belongs to a held{' '}
                    {belongs_to ? (
                        <a href={`#held-${belongs_to.id}`} className={link}>
                            {what}
                        </a>
                    ) : (
                        what
                    )}
                </>
            );
        }

        default:
            return (
                (record.content?.type === 'photos' &&
                    photoReason(record.content, decided)) ||
                'The server could not read or store it'
            );
    }
}

/** What of a sale never was so (018, 024, 025, 030). */
function partsReason(wrong: WrongParts | null) {
    switch (wrong?.why) {
        case 'alone':
            return `${wrong.item} was never sold on its own before this sale.`;
        case 'offer':
            return `${wrong.item} was never offered so with ${wrong.taken_with} before this sale.`;
        case 'variants':
            return `${wrong.item} now comes in variants.`;
        case 'deleted':
            return `${wrong.item} was deleted.`;
        default:
            return `${wrong?.item ?? 'A package'} never had these parts before this sale.`;
    }
}

/** Why a change of a photo waits (021). */
const PHOTOS = {
    photos_locked: 'The work had already started.',
    photo_changed: 'This photo was already changed.',
    photos_full: 'This item already had 5 photos.',
    photo_needed: 'It was the only photo of an item that needs one.',
    sale_voided: 'The sale was voided.',
};

function photoReason(
    { why, undo_first }: Extract<HeldContent, { type: 'photos' }>,
    decided: boolean,
) {
    const words = [
        why && PHOTOS[why],
        undo_first && !decided && 'Undo the start first, then accept.',
    ];

    return words.filter(Boolean).join(' ');
}

function Content({
    content,
    decided,
}: {
    content: HeldContent;
    decided: boolean;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;

    switch (content.type) {
        case 'shift_open':
            return <p>Float {content.opening_float.text}</p>;
        case 'shift_close':
            return <p>Counted {content.counted.text}</p>;
        case 'void_request':
            return (
                <p>
                    {content.sale ? (
                        <>
                            For{' '}
                            <SaleLink to={content.sale}>
                                the sale of {content.sale.total.text},{' '}
                                <DayTime ms={content.sale.ts_ms} tz={tz} />
                            </SaleLink>
                            {': '}
                        </>
                    ) : (
                        'For a held sale: '
                    )}
                    “{content.reason}”
                </p>
            );
        case 'sale':
            return (
                <div className="flex flex-col gap-2">
                    <ul>
                        {content.lines.map((l, i) => (
                            <li key={i}>
                                {l.quantity} × {l.name}, {l.unit_price.text}{' '}
                                each
                                <SoldContents parts={l.parts} />
                                {l.add_ons.map((a, at) => (
                                    <HeldAddOnText
                                        key={at}
                                        add_on={a}
                                        of={
                                            l.quantity > 1
                                                ? `${l.name} ${a.piece}`
                                                : null
                                        }
                                    />
                                ))}
                                {[l, ...l.parts].map((sold, at) => (
                                    <PhotosTaken
                                        key={at}
                                        sold={sold}
                                        decided={decided}
                                    />
                                ))}
                            </li>
                        ))}
                    </ul>
                    {content.add_ons.length > 0 && (
                        <>
                            <OrderLink order={content.adds_to} added />
                            <div>
                                {content.add_ons.map((a, i) => (
                                    <HeldAddOnText
                                        key={i}
                                        add_on={a}
                                        of={a.with && `${a.with} ${a.piece}`}
                                    />
                                ))}
                            </div>
                        </>
                    )}
                    {content.order_number !== null && (
                        <p>
                            Order {content.order_number}
                            {content.name && `, ${content.name}`}
                        </p>
                    )}
                    {content.order_number === null && content.name && (
                        <p>Name on the bag: {content.name}</p>
                    )}
                    {content.name_missing && !decided && (
                        <p>No name, though one was required</p>
                    )}
                    <p>{howPaid(content)}</p>
                    <SaleMarks sale={content} id={content.sale_id} />
                </div>
            );
        case 'queue':
            return (
                <div className="flex flex-col gap-2">
                    <OrderLink order={content.order} />
                    <ul>
                        {content.steps.map((step, i) => (
                            <li key={i}>
                                {plainStepText(step)}
                                {content.name && `: ${content.name}`}
                                {step.reason && `: “${step.reason}”`}
                            </li>
                        ))}
                    </ul>
                </div>
            );
        case 'payment':
            return (
                <div className="flex flex-col gap-2">
                    <OrderLink order={content.order} />
                    <p>{howPaid(content)}</p>
                    <SaleMarks
                        sale={content}
                        id={content.payment_id}
                        photos={paymentPhotos}
                    />
                </div>
            );
        case 'payment_undo':
            return (
                <div className="flex flex-col gap-2">
                    <OrderLink order={content.order} />
                    <p>
                        {content.amount
                            ? `The payment of ${content.amount.text}`
                            : 'A held payment'}
                        : “{content.reason}”
                    </p>
                </div>
            );
        case 'photos':
            return (
                <div className="flex flex-col gap-2">
                    {!content.order && <OrderLink order={null} />}
                    <p>
                        {CHANGED[content.change][0]}{' '}
                        {content.item ?? 'an unknown item'}
                        {content.order && (
                            <>
                                {' of '}
                                <Link
                                    href={orders.show.url(content.order.id)}
                                    className={link}
                                >
                                    order {content.order.number}
                                </Link>
                            </>
                        )}
                        {CHANGED[content.change][1]}
                    </p>
                </div>
            );
        case 'stock':
            return (
                <ul>
                    {content.lines.map((l, i) => (
                        <li key={i}>
                            {[
                                l.counted === null
                                    ? `${l.quantity ?? 0} × ${l.name}`
                                    : `${l.name}: counted ${l.counted}`,
                                l.reason && WRITE_OFF_REASONS[l.reason],
                                l.note,
                            ]
                                .filter(Boolean)
                                .join(' · ')}
                        </li>
                    ))}
                </ul>
            );
    }
}

/** What a change of a photo did, before and after the item and its order. */
const CHANGED: Record<PhotoChange, [string, string]> = {
    added: ['Photo added to', ''],
    replaced: ['Photo of', ' replaced'],
    removed: ['Photo removed from', ''],
};

/** What a line or a part has of the photos it asked for. */
function PhotosTaken({
    sold: { photos, no_photo, photo_missing },
    decided,
}: {
    sold: HeldPhotos;
    decided: boolean;
}) {
    const words = [
        photos > 0 &&
            `${photos} ${photos === 1 ? 'photo' : 'photos'}${decided ? '' : ', not sent yet'}`,
        no_photo && NO_PHOTO[no_photo],
        photo_missing && 'No photo, though one was required',
    ].find(Boolean);

    return words && <span className="block pl-5">{words}</span>;
}

const howPaid = ({ payment, method, reference }: SalePayment) =>
    payment === 'later'
        ? 'Pay later'
        : [paidBy(method?.name), reference && `reference ${reference}`]
              .filter(Boolean)
              .join(', ');

function OrderLink({
    order,
    added = false,
}: {
    order: HeldOrder | null;
    /** The sale added to it. */
    added?: boolean;
}) {
    return (
        <p>
            {order ? (
                <>
                    {added && 'Added to '}
                    <Link href={orders.show.url(order.id)} className={link}>
                        {added ? 'order' : 'Order'} {orderText(order)}
                    </Link>
                </>
            ) : (
                `${added ? 'Added to' : 'For'} a held sale`
            )}
        </p>
    );
}

/** Something taken with a single item, which is named by `of` where that is not clear (024). */
const HeldAddOnText = ({
    add_on: { quantity, item_name, unit_price },
    of,
}: {
    add_on: HeldAddOn;
    of: string | null;
}) => (
    <span className="block pl-5 wrap-anywhere text-muted-foreground">
        {of && `${of}: `}
        {quantity} × {item_name}, {unit_price.text} each
    </span>
);

/**
 * One record that a tablet sent and the server did not store by itself (013 AS6-4): what it is, why
 * it waits, and the owner's answer.
 */
export default function HeldRecordCard({ record }: { record: HeldRecordRow }) {
    const { decision } = record;
    const who = record.attendant ?? 'Someone';

    return (
        <Row
            id={`held-${record.id}`}
            className="scroll-mt-20"
            picture={
                <Initial name={who} className="size-16 self-start text-2xl" />
            }
            title={title(record)}
            below={
                decision ? (
                    <Decided decision={decision} />
                ) : (
                    <Decide record={record} />
                )
            }
        >
            <p>
                {who} · {record.device}
            </p>
            <LateTimes
                always
                ms={record.made_ms}
                arrivedMs={record.arrived_ms}
                certain={record.time_certain}
            />
            <p
                data-testid="held-reason"
                className="mt-2 text-base font-semibold text-foreground"
            >
                <Reason record={record} decided={decision !== null} />
            </p>
            {record.content && (
                <Content content={record.content} decided={decision !== null} />
            )}
            {record.raw && (
                <pre className="mt-2 max-h-48 overflow-auto rounded-lg bg-muted p-3 font-mono text-sm break-all whitespace-pre-wrap">
                    {record.raw}
                </pre>
            )}
        </Row>
    );
}

function Decided({
    decision,
}: {
    decision: NonNullable<HeldRecordRow['decision']>;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;

    return (
        <p>
            {decision.outcome === 'accept' ? 'Accepted' : 'Refused'} by{' '}
            {decision.by}, <DayTime ms={decision.ts_ms} tz={tz} />: “
            {decision.reason}”
        </p>
    );
}

function Decide({ record }: { record: HeldRecordRow }) {
    const form = useForm({ reason: '', with_waiting: false });
    const errors: Partial<Record<string, string>> = form.errors;
    const id = `held-reason-${record.id}`;
    const decide = (outcome: 'accept' | 'refuse', anyway = false) => {
        form.transform((data) => ({ ...data, outcome, anyway }));
        form.post(heldDecisions.store.url(record.id), {
            preserveScroll: true,
        });
    };

    return (
        <form
            onSubmit={(e) => e.preventDefault()}
            className="flex max-w-xl flex-col gap-4 border-t pt-4"
        >
            <p className="text-muted-foreground">
                Not in any total until you decide.
            </p>
            <FormError errors={errors} />
            <Field
                id={id}
                label="Reason"
                autoComplete="off"
                maxLength={200}
                value={form.data.reason}
                onChange={(e) => form.setData('reason', e.target.value)}
                error={errors.reason}
            />
            {record.waiting > 0 && (
                <Label className="flex min-h-11 items-center gap-3 text-base leading-normal font-normal">
                    <Checkbox
                        className="size-5"
                        checked={form.data.with_waiting}
                        onCheckedChange={(ticked) =>
                            form.setData('with_waiting', ticked === true)
                        }
                    />
                    <span>
                        Same answer for the{' '}
                        {record.waiting === 1
                            ? '1 record'
                            : `${record.waiting} records`}{' '}
                        of this {parent(record.kind)}
                    </span>
                </Label>
            )}
            {errors.outcome && (
                <p role="alert" className="text-destructive">
                    {errors.outcome}
                </p>
            )}
            <div className="flex flex-wrap gap-3">
                <Button
                    type="button"
                    disabled={form.processing}
                    onClick={() => decide('accept')}
                >
                    Accept
                </Button>
                <Button
                    type="button"
                    variant="outline"
                    disabled={form.processing}
                    onClick={() => decide('refuse')}
                >
                    Refuse
                </Button>
                {errors._code && CAN_ACCEPT_ANYWAY.includes(errors._code) && (
                    <Button
                        type="button"
                        variant="outline"
                        disabled={form.processing}
                        onClick={() => decide('accept', true)}
                    >
                        Accept anyway
                    </Button>
                )}
            </div>
        </form>
    );
}
