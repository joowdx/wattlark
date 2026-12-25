import { usePage } from '@inertiajs/react';
import { Fragment, useState } from 'react';
import CodeKindTag from '@/components/CodeKindTag';
import ShopMark from '@/components/ShopMark';
import { Button } from '@/components/ui/button';
import { moneyText } from '@/lib/money';
import { paymentMethodCodes, withFilters } from '@/lib/routes';
import type { CounterMethod, SharedProps } from '@/types';

/** The amount, and the number that a customer types. */
const FIGURE = 'text-3xl font-bold tabular-nums';

/**
 * What a customer pays by (015 US2): the shop, the method, its code with the amount in it and the
 * account to check, or the number to type. Give it the method's version as its key, so that a
 * refused code is forgotten with the method.
 */
export default function PaymentCard({
    method,
    totalMinor,
}: {
    method: CounterMethod;
    totalMinor: number;
}) {
    const shop = usePage<SharedProps>().props.currentShop!;
    const [refused, setRefused] = useState(false);
    const { code } = method;
    const amount = moneyText(totalMinor, shop.currency);
    const inCode = code?.takes_amount === true && !refused;

    return (
        <section
            aria-label={`Pay with ${method.name}`}
            className="flex max-w-sm flex-col gap-3"
        >
            {/* The code has a white edge of its own, so only the text keeps away from the card's edge. */}
            <div className="flex flex-col items-center gap-1 rounded-xl bg-white py-4 text-center text-neutral-900 [&>p]:px-4">
                {shop.icon && <ShopMark icon={shop.icon} size={56} />}
                <p className="text-sm">{shop.name}</p>
                <p className="text-lg font-semibold">{method.name}</p>
                {code && (
                    <>
                        <CodeKindTag kind={code.kind} />
                        <CodePicture
                            method={method}
                            totalMinor={inCode ? totalMinor : null}
                            alt={['Code for ' + amount, method.name]
                                .concat(code.account_name ?? [])
                                .join(', ')}
                        />
                        {code.account_name && (
                            <p className="font-medium">{code.account_name}</p>
                        )}
                        {code.full_name && <p>{code.full_name}</p>}
                    </>
                )}
                {method.number && <AccountNumber number={method.number} />}
                <p className={FIGURE}>{amount}</p>
            </div>
            {inCode && (
                <Button
                    type="button"
                    variant="ghost"
                    className="self-center"
                    onClick={() => setRefused(true)}
                >
                    Code not accepted
                </Button>
            )}
            {code && !inCode && (
                <p className="text-center text-sm">
                    The customer types {amount}.
                </p>
            )}
        </section>
    );
}

/** Whole at any length: a new line comes after a space or hyphen, or where the line is full. */
function AccountNumber({ number }: { number: string }) {
    const [first, ...others] = number.split('-');

    return (
        <p className={`${FIGURE} max-w-full wrap-anywhere`}>
            {first}
            {others.map((digits, i) => (
                <Fragment key={i}>
                    -<wbr />
                    {digits}
                </Fragment>
            ))}
        </p>
    );
}

/** The server's drawing of a method's code, with an amount in it or without one. */
function CodePicture({
    method,
    totalMinor,
    alt,
}: {
    method: CounterMethod;
    totalMinor: number | null;
    alt: string;
}) {
    const [failed, setFailed] = useState<string | null>(null);
    const src = withFilters(paymentMethodCodes.show.url(method.id), {
        amount_minor: totalMinor?.toString(),
        // Named by its version, or a browser shows the code it replaced.
        version: method.version_id,
    });

    if (failed === src) {
        return (
            <p role="alert" className="py-8 text-sm text-red-700">
                This code cannot be shown. Use another payment method.
            </p>
        );
    }

    return (
        <img
            // A new picture each time: the old one would stay under the new amount until it loads.
            key={src}
            src={src}
            alt={alt}
            onError={() => setFailed(src)}
            className="aspect-square w-88 max-w-full"
        />
    );
}
