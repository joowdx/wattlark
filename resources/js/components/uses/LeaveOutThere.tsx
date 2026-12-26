import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { namesText } from '@/lib/meters';
import { askedPackages } from '@/lib/usesForm';
import type { DraftUse } from '@/lib/usesForm';
import type { CatalogueItem } from '@/types';

/** The packages that already hold a product, for what an item in them newly uses (027 AS4-3). */
export default function LeaveOutThere({
    rows,
    uses,
    items,
    onSaveAndOpen,
}: {
    /** The item in the price list, one row for each variant; none while it is being added. */
    rows: CatalogueItem[];
    uses: DraftUse[];
    /** The whole price list. */
    items: CatalogueItem[];
    /** Told which package to open, just before it submits the form around it. */
    onSaveAndOpen: (box: CatalogueItem) => void;
}) {
    return (
        <div aria-live="polite" className="flex flex-col gap-3 empty:hidden">
            {askedPackages(rows, uses, items).map(
                ({ box, holds, products }) => (
                    <Alert
                        key={box.id}
                        role={undefined}
                        className="border border-warning/50 bg-warning/10"
                    >
                        <AlertDescription className="flex flex-col items-start gap-3 text-foreground">
                            <span>
                                {box.name} also has {holds}. Leave{' '}
                                {namesText(products.map((p) => p.name))} out
                                there?
                            </span>
                            <Button
                                // Not a submit button: Enter in a field would press it.
                                type="button"
                                variant="outline"
                                className="h-auto min-h-11 text-left whitespace-normal"
                                onClick={(e) => {
                                    onSaveAndOpen(box);
                                    e.currentTarget.form!.requestSubmit();
                                }}
                            >
                                Save and open {box.name}
                            </Button>
                        </AlertDescription>
                    </Alert>
                ),
            )}
        </div>
    );
}
