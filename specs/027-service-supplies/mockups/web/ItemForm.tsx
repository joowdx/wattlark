import { useRef, useState } from 'react';
import type { ReactNode } from 'react';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import FormOverlay from '@/components/FormOverlay';
import { OverlayBody, OverlayFooter } from '@/components/OverlayForm';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import {
    Field as FieldRow,
    FieldDescription,
    FieldError,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import { useKept, useOverlay } from '@/hooks/useOverlay';
import {
    ThingPicture,
    amountText,
    isLeftOut,
    listed,
    number,
    packagesWith,
    plural,
    save,
    soldAs,
    thing,
    usersOf,
} from './data';
import type { LeftOut, Sold, Thing } from './data';
import { UsesFields, draftOf, problemOf, useOf } from './Uses';

/** The form of an item with what 027 adds; the rest of the form is as it is today. */
export default function ItemForm({
    of,
    onOpen,
    onClose,
}: {
    of: Thing;
    onOpen: (id: string) => void;
    onClose: () => void;
}) {
    return (
        <FormOverlay title={`Edit ${of.name}`} onClose={onClose}>
            {of.kind === 'product' ? (
                <ProductForm of={of} />
            ) : of.kind === 'package' ? (
                <PackageForm of={of} />
            ) : (
                <ServiceForm of={of} onOpen={onOpen} />
            )}
        </FormOverlay>
    );
}

const priceText = (minor: number) => (minor ? (minor / 100).toFixed(2) : '');
const minorOf = (text: FormDataEntryValue | null) =>
    Math.round(Number(text) * 100) || 0;

/** `onSave` says whether it was saved, and gets what the fields hold. */
function Form({
    of,
    held,
    price = true,
    priceError,
    beside,
    onSave,
    children,
}: {
    of: Thing;
    held: unknown;
    price?: boolean;
    priceError?: string;
    beside?: ReactNode;
    onSave: (data: FormData) => boolean;
    children: ReactNode;
}) {
    const { close, leave } = useOverlay();
    const form = useRef<HTMLFormElement>(null);
    useKept(() => form.current!);

    return (
        <form
            ref={form}
            className="flex min-h-0 flex-col"
            onSubmit={(e) => {
                e.preventDefault();

                if (onSave(new FormData(e.currentTarget))) {
                    close();
                }
            }}
        >
            <OverlayBody>
                <div className="flex items-start gap-5 phone:gap-3">
                    <ThingPicture of={of} size={76} />
                    <div className="flex min-w-0 flex-1 flex-col gap-5">
                        <Field
                            id="name"
                            name="name"
                            label="Name"
                            autoComplete="off"
                            defaultValue={of.name}
                        />
                        {beside}
                        {price && !of.variants && (
                            <Field
                                id="price"
                                name="price"
                                label="Price"
                                inputMode="decimal"
                                autoComplete="off"
                                defaultValue={priceText(of.price)}
                                error={priceError}
                            />
                        )}
                    </div>
                </div>
                {children}
                <input type="hidden" name="held" value={JSON.stringify(held)} />
            </OverlayBody>
            <OverlayFooter>
                <Button type="submit">Save</Button>
                <Button type="button" variant="outline" onClick={() => leave()}>
                    Cancel
                </Button>
            </OverlayFooter>
        </form>
    );
}

function ServiceForm({
    of,
    onOpen,
}: {
    of: Thing;
    onOpen: (id: string) => void;
}) {
    const [drafts, setDrafts] = useState(() =>
        (of.uses ?? []).map((u) => draftOf(of, u)),
    );
    const [tried, setTried] = useState(false);
    const keep = () => {
        setTried(true);

        if (drafts.some(problemOf)) {
            return false;
        }

        save(of.id, { uses: drafts.map(useOf) });

        return true;
    };

    return (
        <Form of={of} held={drafts} onSave={keep}>
            <UsesFields
                of={of}
                drafts={drafts}
                tried={tried}
                onChange={setDrafts}
            />
            <InPackages
                of={of}
                products={drafts.map((d) => d.id)}
                onOpen={(id) => keep() && onOpen(id)}
            />
        </Form>
    );
}

/** The packages that already hold a product, for what this item newly uses (AS4-3). */
function InPackages({
    of,
    products,
    onOpen,
}: {
    of: Thing;
    products: string[];
    onOpen: (id: string) => void;
}) {
    const asked = packagesWith(of.id).flatMap((box) => {
        const both = products.filter(
            (id) =>
                !of.uses?.some((u) => u.id === id) &&
                !isLeftOut(box, of.id, id),
        );
        const holds =
            box.parts!.find((p) => p.items.some((id) => both.includes(id))) ??
            box.parts!.find((p) =>
                p.items.some((id) => thing(id).kind === 'product'),
            );

        return holds && both.length ? [{ box, holds, both }] : [];
    });

    return asked.map(({ box, holds, both }) => (
        <Alert
            key={box.id}
            role="status"
            className="border-warning/50 bg-warning/10"
        >
            <AlertDescription className="flex flex-col items-start gap-3 text-foreground">
                <span>
                    {box.name} also has a{' '}
                    {(holds.name ?? thing(holds.items[0]).name).toLowerCase()}.
                    Leave {listed.format(both.map((id) => thing(id).name))} out
                    there?
                </span>
                <Button
                    type="button"
                    variant="outline"
                    onClick={() => onOpen(box.id)}
                >
                    Save and open {box.name}
                </Button>
            </AlertDescription>
        </Alert>
    ));
}

const WAYS: { value: Sold; label: string }[] = [
    { value: 'own', label: 'On its own' },
    { value: 'add_on', label: 'Add-on only' },
    { value: 'choice', label: 'Choice only' },
    { value: 'not_sold', label: 'Not sold' },
];

function ProductForm({ of }: { of: Thing }) {
    const [sold, setSold] = useState(soldAs(of));
    const [errors, setErrors] = useState<{
        sold?: string;
        price?: string;
        pack?: string;
    }>({});
    const [pack, setPack] = useState({
        name: of.pack?.name ?? '',
        units: of.pack ? String(of.pack.units) : '',
    });
    const [unit, setUnit] = useState(of.unit ?? '');
    const users = usersOf(of.id);
    const holds = Number(pack.units);
    const packed =
        pack.name.trim() !== '' && Number.isInteger(holds) && holds >= 2;
    const keep = (data: FormData) => {
        const inside = packagesWith(of.id).map((t) => t.name);
        const found = {
            sold:
                sold === 'not_sold' && inside.length
                    ? `Take it out of ${listed.format(inside)} first.`
                    : undefined,
            price:
                sold !== 'not_sold' && !minorOf(data.get('price'))
                    ? 'Type a price.'
                    : undefined,
            pack:
                !packed && (pack.name || pack.units)
                    ? 'Type a name and how many it holds.'
                    : undefined,
        };
        setErrors(found);

        if (Object.values(found).some(Boolean)) {
            return false;
        }

        save(of.id, {
            sold,
            unit,
            addOnOnly: sold !== 'own',
            price: sold === 'not_sold' ? 0 : minorOf(data.get('price')),
            pack: packed ? { name: pack.name.trim(), units: holds } : undefined,
        });

        return true;
    };

    return (
        <Form
            of={of}
            held={[sold, pack, unit]}
            price={sold !== 'not_sold'}
            priceError={errors.price}
            onSave={keep}
            beside={
                <Field
                    id="sold"
                    label="Sold"
                    error={errors.sold}
                    hint={
                        sold === 'not_sold'
                            ? 'Only for the shop. It has a stock and no price.'
                            : undefined
                    }
                >
                    <Choice
                        id="sold"
                        value={sold}
                        onValueChange={(v) => setSold(v as Sold)}
                        options={WAYS}
                        aria-invalid={errors.sold ? true : undefined}
                        aria-describedby={
                            errors.sold ? 'sold-error' : undefined
                        }
                    />
                </Field>
            }
        >
            <div className="grid grid-cols-2 items-start gap-5 phone:gap-3.5">
                <Field
                    id="unit"
                    name="unit"
                    label={
                        sold === 'not_sold' ? 'Counted by the' : 'Sold by the'
                    }
                    hint="Like sachet or ml."
                    autoComplete="off"
                    value={unit}
                    onChange={(e) => setUnit(e.target.value)}
                />
                <Field
                    id="low"
                    name="low"
                    label="Low at"
                    hint="Empty for no warning."
                    inputMode="numeric"
                    autoComplete="off"
                    defaultValue={of.low}
                />
            </div>
            <FieldSet className="min-w-0 gap-3">
                <FieldLegend variant="label" className="mb-0">
                    Comes in
                </FieldLegend>
                <FieldDescription>
                    What a delivery comes in. Leave it empty if you count only
                    single units.
                </FieldDescription>
                <div className="grid grid-cols-2 items-start gap-5 phone:gap-3.5">
                    <Field
                        id="pack-name"
                        name="pack_name"
                        label="Name"
                        placeholder="Like jug"
                        autoComplete="off"
                        value={pack.name}
                        onChange={(e) =>
                            setPack({ ...pack, name: e.target.value })
                        }
                        aria-invalid={errors.pack ? true : undefined}
                    />
                    <Field
                        id="pack-units"
                        name="pack_units"
                        label="How many in one"
                        placeholder="Like 4000"
                        inputMode="numeric"
                        autoComplete="off"
                        value={pack.units}
                        onChange={(e) =>
                            setPack({ ...pack, units: e.target.value })
                        }
                        aria-invalid={errors.pack ? true : undefined}
                    />
                </div>
                <FieldError className="font-semibold">{errors.pack}</FieldError>
                {packed && (
                    <p className="text-sm">
                        1 {pack.name.trim()} is {number(holds)} {unit}
                    </p>
                )}
            </FieldSet>
            <section aria-labelledby="used-by" className="flex flex-col gap-3">
                <h3 id="used-by" className="text-sm font-medium">
                    Used by
                </h3>
                {users.length === 0 && (
                    <p className="text-sm text-muted-foreground">
                        Nothing uses it yet. Set it in the form of a wash, a dry
                        or a service.
                    </p>
                )}
                <ul className="flex flex-col gap-3 empty:hidden">
                    {users.map(({ item, use }) => (
                        <li key={item.id} className="flex items-center gap-3">
                            <ThingPicture of={item} size={44} />
                            <div className="min-w-0 flex-1">
                                <p className="font-semibold wrap-anywhere">
                                    {item.name}
                                </p>
                                <p className="text-sm text-muted-foreground">
                                    {amountText(use)}
                                </p>
                            </div>
                        </li>
                    ))}
                </ul>
            </section>
        </Form>
    );
}

function PackageForm({ of }: { of: Thing }) {
    const [leftOut, setLeftOut] = useState<LeftOut[]>(of.leftOut ?? []);
    const inside = of
        .parts!.flatMap((p) =>
            p.items.map((id) => ({ choice: p.name, item: thing(id) })),
        )
        .filter(({ item }) => item.uses?.length);

    return (
        <Form
            of={of}
            held={leftOut}
            onSave={() => {
                save(of.id, { leftOut });

                return true;
            }}
        >
            <section aria-labelledby="in-it" className="flex flex-col gap-1.5">
                <h3 id="in-it" className="text-sm font-medium">
                    In the package
                </h3>
                <p className="text-sm text-muted-foreground">
                    {of
                        .parts!.map((p) =>
                            p.name
                                ? `${p.name} (${p.items.map((id) => thing(id).name).join(', ')})`
                                : thing(p.items[0]).name,
                        )
                        .join(', ')}
                </p>
            </section>
            <FieldSet className="min-w-0 gap-3">
                <FieldLegend variant="label" className="mb-0">
                    Uses
                </FieldLegend>
                <FieldDescription>
                    {inside.length
                        ? 'What is in it uses this. Untick what the shop does not put in with this package.'
                        : 'Nothing in it uses a product.'}
                </FieldDescription>
                {inside.map(({ choice, item }) => (
                    <FieldSet key={item.id} className="gap-1">
                        <FieldLegend
                            variant="label"
                            className="mb-0 text-muted-foreground"
                        >
                            {choice
                                ? `${item.name}, when picked as ${choice.toLowerCase()}`
                                : item.name}
                        </FieldLegend>
                        {item.uses!.map((u) => {
                            const out = leftOut.some(
                                (o) => o.item === item.id && o.product === u.id,
                            );
                            const id = `keeps-${item.id}-${u.id}`;

                            return (
                                <FieldRow
                                    key={u.id}
                                    orientation="horizontal"
                                    className="gap-3"
                                >
                                    <Checkbox
                                        id={id}
                                        className="size-5"
                                        checked={!out}
                                        onCheckedChange={(on) =>
                                            setLeftOut(
                                                on === true
                                                    ? leftOut.filter(
                                                          (o) =>
                                                              !(
                                                                  o.item ===
                                                                      item.id &&
                                                                  o.product ===
                                                                      u.id
                                                              ),
                                                      )
                                                    : [
                                                          ...leftOut,
                                                          {
                                                              item: item.id,
                                                              product: u.id,
                                                          },
                                                      ],
                                            )
                                        }
                                    />
                                    <FieldLabel
                                        htmlFor={id}
                                        className="min-h-13 min-w-0 flex-1 items-center gap-3 font-normal"
                                    >
                                        <ThingPicture
                                            of={thing(u.id)}
                                            size={44}
                                            className={out ? 'opacity-40' : ''}
                                        />
                                        <span className="min-w-0 flex-1">
                                            <span
                                                className={
                                                    out
                                                        ? 'block font-semibold text-muted-foreground'
                                                        : 'block font-semibold'
                                                }
                                            >
                                                {thing(u.id).name}
                                            </span>
                                            <span className="block text-sm text-muted-foreground">
                                                {out
                                                    ? 'Left out'
                                                    : amountText(u)}
                                            </span>
                                        </span>
                                    </FieldLabel>
                                </FieldRow>
                            );
                        })}
                    </FieldSet>
                ))}
            </FieldSet>
        </Form>
    );
}
