import { FieldError } from '@/components/ui/field';
import SetPrices from '@/components/variants/SetPrices';
import VariantCells from '@/components/variants/VariantCells';
import type { VariantDraft } from '@/hooks/useVariantDraft';
import { combined, howMany, MOST_VARIANTS } from '@/lib/variantDraft';
import type { Errors } from '@/lib/variantDraft';
import { cn } from '@/lib/utils';

const COLUMNS = {
    product: 'min-[768px]:grid-cols-[minmax(0,1fr)_6.5rem_5rem_5rem_3.75rem]',
    service: 'grid-cols-[minmax(0,1fr)_6.5rem_3.75rem]',
};

/** Every combination of the values, each on or off with its price, and the stock of a product. */
export default function VariantTable({
    id,
    draft: { isProduct, options, cell, setCells },
    errors,
}: {
    id: string;
    draft: VariantDraft;
    errors: Errors;
}) {
    const many = howMany(options);
    const rows = combined(options);
    const off = rows.filter((row) => !cell(row).on).length;
    const columns = isProduct ? COLUMNS.product : COLUMNS.service;
    const setPrice = (price: string, value?: string) =>
        setCells(
            Object.fromEntries(
                rows
                    .filter(
                        (row) =>
                            cell(row).on &&
                            (!value || row.values.some((v) => v.key === value)),
                    )
                    .map(({ key }) => [key, { price }]),
            ),
        );

    return (
        <section aria-label="All variants" className="flex flex-col gap-4">
            <div>
                <h3 className="text-lg leading-tight font-bold">
                    {many === 1 ? '1 variant' : `${many} variants`}
                </h3>
                {off > 0 && (
                    <p className="text-sm text-muted-foreground">{off} off</p>
                )}
                <FieldError className="mt-1 font-semibold">
                    {many > MOST_VARIANTS
                        ? `That makes ${many} variants. At most ${MOST_VARIANTS} are possible.`
                        : errors.variants}
                </FieldError>
            </div>
            {rows.length > 1 && (
                <SetPrices id={id} options={options} onSet={setPrice} />
            )}
            {rows.length > 0 && (
                <div>
                    <div
                        aria-hidden="true"
                        className={cn(
                            'grid gap-x-3 border-b pb-2 text-sm font-semibold text-muted-foreground',
                            columns,
                            isProduct && 'max-[767px]:hidden',
                        )}
                    >
                        <span>Variant</span>
                        <span>Price</span>
                        {isProduct && (
                            <>
                                <span>On shelf</span>
                                <span>Low at</span>
                            </>
                        )}
                        <span className="text-right">On sale</span>
                    </div>
                    <ul>
                        {rows.map((row) => (
                            <VariantCells
                                key={row.key}
                                id={id}
                                of={row}
                                isProduct={isProduct}
                                columns={columns}
                                cell={cell(row)}
                                errors={errors}
                                onChange={(to) => setCells({ [row.key]: to })}
                            />
                        ))}
                    </ul>
                </div>
            )}
        </section>
    );
}
