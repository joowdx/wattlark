import { Link, useForm, usePage } from '@inertiajs/react';
import { useState } from 'react';
import type { ReactNode } from 'react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import LateTimes from '@/components/LateTimes';
import SaleMarks from '@/components/SaleMarks';
import { ShopTime } from '@/components/ShopTime';
import { Button } from '@/components/ui/button';
import {
    Card,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
} from '@/components/ui/card';
import { WRITE_OFF_REASONS, paidBy } from '@/lib/labels';
import { heldDecisions, noShiftSales, shifts } from '@/lib/routes';
import type {
    HeldContent,
    HeldRecordRow,
    RecordKind,
    SaleRef,
    SharedProps,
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
};

/** The word for the record others belong to. */
const parent = (kind: RecordKind | null) =>
    kind === 'shift_open' ? 'shift' : 'sale';

/** Problems the owner can see and still accept the record with. */
const CAN_ACCEPT_ANYWAY = ['reference_used', 'unknown_price'];

function title({ kind, content }: HeldRecordRow): string {
    if (content?.type === 'sale') {
        return `Sale of ${content.total.text}`;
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
function Reason({ record }: { record: HeldRecordRow }): ReactNode {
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
        case 'shift_already_closed':
            return 'This shift is already closed';
        case 'void_live':
            return 'This sale already has a void request';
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
            return 'The server could not read or store it';
    }
}

function Content({ content }: { content: HeldContent }) {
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
                                <ShopTime
                                    ms={content.sale.ts_ms}
                                    tz={tz}
                                    seconds={false}
                                    showZone={false}
                                />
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
                                {l.quantity} × {l.name}
                                {l.machine && ` on ${l.machine}`},{' '}
                                {l.unit_price.text} each
                            </li>
                        ))}
                    </ul>
                    <p>
                        {paidBy(content.method?.name)}
                        {content.reference &&
                            `, reference ${content.reference}`}
                    </p>
                    <SaleMarks sale={content} id={content.sale_id} />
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

/**
 * One record that a tablet sent and the server did not store by itself (013 AS6-4): what it is, why
 * it waits, and the owner's answer.
 */
export default function HeldRecordCard({ record }: { record: HeldRecordRow }) {
    const { decision } = record;

    return (
        <li id={`held-${record.id}`} className="scroll-mt-20">
            <Card>
                <CardHeader>
                    <CardTitle>{title(record)}</CardTitle>
                    <CardDescription>
                        {record.attendant ?? 'Someone'} · {record.device}
                        <LateTimes
                            always
                            ms={record.made_ms}
                            arrivedMs={record.arrived_ms}
                            certain={record.time_certain}
                            className="text-sm"
                        />
                    </CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-4 text-sm">
                    <p data-testid="held-reason" className="font-medium">
                        <Reason record={record} />
                    </p>
                    {record.content && (
                        <div className="text-muted-foreground">
                            <Content content={record.content} />
                        </div>
                    )}
                    {record.raw && (
                        <pre className="max-h-48 overflow-auto rounded-lg bg-muted p-3 font-mono text-xs break-all whitespace-pre-wrap">
                            {record.raw}
                        </pre>
                    )}
                    {decision ? (
                        <Decided decision={decision} />
                    ) : (
                        <Decide record={record} />
                    )}
                </CardContent>
            </Card>
        </li>
    );
}

function Decided({
    decision,
}: {
    decision: NonNullable<HeldRecordRow['decision']>;
}) {
    const tz = usePage<SharedProps>().props.currentShop!.time_zone;
    const [nowMs] = useState(() => Date.now());

    return (
        <p>
            {decision.outcome === 'accept' ? 'Accepted' : 'Refused'} by{' '}
            {decision.by},{' '}
            <ShopTime
                ms={decision.ts_ms}
                tz={tz}
                seconds={false}
                showZone={false}
                nowMs={nowMs}
            />
            : “{decision.reason}”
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
            className="flex max-w-md flex-col gap-4 border-t pt-4"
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
                <label className="flex min-h-11 items-center gap-3">
                    <input
                        type="checkbox"
                        className="size-5 accent-primary"
                        checked={form.data.with_waiting}
                        onChange={(e) =>
                            form.setData('with_waiting', e.target.checked)
                        }
                    />
                    <span>
                        Same answer for the{' '}
                        {record.waiting === 1
                            ? '1 record'
                            : `${record.waiting} records`}{' '}
                        of this {parent(record.kind)}
                    </span>
                </label>
            )}
            {errors.outcome && (
                <p role="alert" className="text-destructive-foreground">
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
