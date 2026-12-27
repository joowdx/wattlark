import Picture from '@/components/Picture';
import { Checkbox } from '@/components/ui/checkbox';
import {
    Field as FieldRow,
    FieldDescription,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import { amountText } from '@/lib/packs';
import { isLeftOut, usingParts } from '@/lib/usesForm';
import type { UsingPart } from '@/lib/usesForm';
import { cn } from '@/lib/utils';
import type { CatalogueItem, LeftOut, NamedUse, PackagePart } from '@/types';

/** What the parts and picks of a package use, each ticked unless it is left out there (027 US4). */
export default function PackageUses({
    id,
    parts,
    items,
    leftOut,
    onChange,
}: {
    id: string;
    /** The parts as they are in the form now. */
    parts: PackagePart[];
    /** The whole price list. */
    items: CatalogueItem[];
    leftOut: LeftOut[];
    onChange: (leftOut: LeftOut[]) => void;
}) {
    const using = usingParts(parts, items);
    const keep = (part: string, item_id: string, keeps: boolean) => {
        const others = leftOut.filter(
            (o) => !(o.part === part && o.item_id === item_id),
        );
        onChange(keeps ? others : [...others, { part, item_id }]);
    };

    return (
        <FieldSet className="min-w-0 gap-3">
            <FieldLegend variant="label" className="mb-0">
                Uses
            </FieldLegend>
            <FieldDescription>
                {using.length > 0
                    ? 'What is in it uses this. Untick what the shop does not put in with this package.'
                    : 'Nothing in it uses a product.'}
            </FieldDescription>
            {using.map((part) => (
                <FieldSet key={part.item.id} className="min-w-0 gap-1">
                    <FieldLegend
                        variant="label"
                        className="mb-0 wrap-anywhere text-muted-foreground"
                    >
                        {partText(part)}
                    </FieldLegend>
                    {part.item.uses!.map((use) => (
                        <UseTick
                            key={use.item_id}
                            id={`${id}-keeps-${part.item.id}-${use.item_id}`}
                            use={use}
                            product={items.find((i) => i.id === use.item_id)}
                            keeps={
                                !isLeftOut(leftOut, part.item.id, use.item_id)
                            }
                            onChange={(keeps) =>
                                keep(part.item.id, use.item_id, keeps)
                            }
                        />
                    ))}
                </FieldSet>
            ))}
            {/* What is ticked here counts for the question before the form is thrown away. */}
            <input
                type="hidden"
                name="left_out"
                value={JSON.stringify(
                    leftOut.map((o) => `${o.part} ${o.item_id}`).sort(),
                )}
            />
        </FieldSet>
    );
}

const partText = ({ item, choice }: UsingPart) =>
    choice === null
        ? item.name
        : `${item.name}, when picked as ${choice.trim().toLowerCase() || 'a choice'}`;

function UseTick({
    id,
    use,
    product,
    keeps,
    onChange,
}: {
    id: string;
    use: NamedUse;
    product?: CatalogueItem;
    keeps: boolean;
    onChange: (keeps: boolean) => void;
}) {
    return (
        <FieldRow orientation="horizontal" className="gap-3">
            <Checkbox
                id={id}
                className="size-5"
                checked={keeps}
                onCheckedChange={(on) => onChange(on === true)}
            />
            <FieldLabel
                htmlFor={id}
                className="min-h-13 min-w-0 flex-1 items-center gap-3 font-normal"
            >
                <Picture
                    kind="product"
                    icon={product?.icon}
                    colour={product?.colour}
                    size={44}
                    className={cn(!keeps && 'opacity-40')}
                />
                <span className="min-w-0 flex-1">
                    <span
                        className={cn(
                            'block font-semibold wrap-anywhere',
                            !keeps && 'text-muted-foreground',
                        )}
                    >
                        {use.name}
                    </span>{' '}
                    <span className="block text-sm text-muted-foreground">
                        {keeps ? amountText(use.amount, use.unit) : 'Left out'}
                    </span>
                </span>
            </FieldLabel>
        </FieldRow>
    );
}
