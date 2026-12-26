import { InfiniteScroll, usePage } from '@inertiajs/react';
import type { InfiniteScrollRef } from '@inertiajs/core';
import { useRef, useState } from 'react';
import { openerId } from '@/components/PaymentRow';
import PaymentSheet from '@/components/PaymentSheet';
import PaymentTable from '@/components/PaymentTable';
import { Button } from '@/components/ui/button';
import { useOpenPayment } from '@/hooks/useOpenPayment';
import { usePaymentChanges } from '@/hooks/usePaymentChanges';
import type { SharedProps, TakenPayment } from '@/types';

const ROWS = 'payment-rows';
const NOT_LOADED = 'Older payments could not be loaded.';

/** Payments that go on loading as the owner scrolls, and the one that is open (026 US1, US2). */
export default function PaymentList({
    payments,
    count,
    tz,
    name,
    end,
}: {
    /** The pages that are loaded. */
    payments: TakenPayment[];
    /** With those not loaded yet. */
    count: number;
    tz: string;
    /** Of this list in the browser's history, where the owner's changes are kept. */
    name: string;
    /** What stands under the last one. */
    end: string;
}) {
    const { props, scrollProps } = usePage<SharedProps>();
    const hasNext = Boolean(scrollProps?.payments?.nextPage);
    const changes = usePaymentChanges(name);
    const rows = payments.map(changes.now);
    const scroll = useRef<InfiniteScrollRef>(null);
    const [failed, setFailed] = useState(false);
    const [mountMs] = useState(() => Date.now());
    const fetchNext = () => scroll.current?.fetchNext();
    const opened = useOpenPayment(rows, fetchNext);
    const { payment } = opened;
    const loadFailed = () => {
        setFailed(true);

        // The page says it, so Inertia need not.
        return false;
    };

    return (
        <>
            <InfiniteScroll
                ref={scroll}
                data="payments"
                itemsElement={`#${ROWS}`}
                onlyNext
                preserveUrl
                params={{
                    onBefore: () => setFailed(false),
                    onHttpException: loadFailed,
                    onNetworkError: loadFailed,
                }}
                next={({ loading, hasMore }) => (
                    <p
                        role="status"
                        className="flex min-h-14 flex-wrap items-center justify-center gap-3 text-muted-foreground"
                    >
                        {loading && 'Loading…'}
                        {!loading && failed && (
                            <>
                                {NOT_LOADED}
                                <Button
                                    variant="outline"
                                    size="sm"
                                    onClick={fetchNext}
                                >
                                    Try again
                                </Button>
                            </>
                        )}
                        {!loading && !failed && !hasMore && end}
                    </p>
                )}
            >
                <PaymentTable
                    id={ROWS}
                    rows={rows}
                    tz={tz}
                    nowMs={props.frame?.server_now_ms ?? mountMs}
                    changes={changes}
                    onOpen={opened.open}
                />
            </InfiniteScroll>
            {payment && (
                <PaymentSheet
                    payment={changes.now(payment)}
                    tz={tz}
                    changes={changes}
                    steps={{
                        at: opened.at,
                        of: hasNext
                            ? Math.max(count, opened.loaded + 1)
                            : opened.loaded,
                        onStep: opened.step,
                        trouble: failed && NOT_LOADED,
                    }}
                    onUndone={() => changes.undone(payment)}
                    onClose={opened.close}
                    onFocusBack={() =>
                        document.getElementById(openerId(payment.id))?.focus()
                    }
                />
            )}
        </>
    );
}
