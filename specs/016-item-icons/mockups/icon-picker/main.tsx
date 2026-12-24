import './app.css';
import { CheckIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import Choice from '@/components/Choice';
import DataTable from '@/components/DataTable';
import Field from '@/components/Field';
import Mosaic from '@/components/Mosaic';
import Named from '@/components/Named';
import PageHeader from '@/components/PageHeader';
import MachinePicture from '@/components/Picture';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { cn } from '@/lib/utils';
import {
    Dialog,
    DialogContent,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from './dialog';
import {
    Sheet,
    SheetContent,
    SheetFooter,
    SheetHeader,
    SheetTitle,
} from './sheet';
import { I, T } from './data.js';

type Kind = 'washer' | 'dryer' | 'service' | 'product';
type Item = {
    id: number;
    name: string;
    kind: Kind;
    price: string;
    icon: string;
    tint: string;
    unit: string;
    low: string;
    opening: string;
    hand: string;
};
const ICONS = I as Record<string, [string, string, string][]>;
const COLORS = T as [string, string, string][];
const KINDS: Record<Kind, string> = {
    washer: 'Washer service',
    dryer: 'Dryer service',
    service: 'Service',
    product: 'Product',
};
let next = 0;
const it = (
    name: string,
    kind: Kind,
    price: string,
    icon = '',
    tint = '',
    unit = '',
    low = '',
    hand = '',
): Item => ({
    id: next++,
    name,
    kind,
    price,
    icon,
    tint,
    unit,
    low,
    opening: '0',
    hand,
});
const START = [
    it('Wash', 'washer', '60.00'),
    it('Dry', 'dryer', '70.00'),
    it('Bleach', 'product', '20.00', 'bleach', 'Indigo', 'bottle', '3', '12'),
    it(
        'Detergent sachet',
        'product',
        '15.00',
        'sachet',
        'Violet',
        'sachet',
        '10',
        '40',
    ),
    it(
        'Fabric conditioner',
        'product',
        '12.00',
        'conditioner',
        'Pink',
        'sachet',
        '10',
        '36',
    ),
    it('Folding', 'service', '30.00', 'folded', 'Teal'),
    it('Ironing', 'service', '25.00', 'iron', 'Sky'),
    it(
        'Laundry bag',
        'product',
        '45.00',
        'laundry-bag',
        'Tan',
        'piece',
        '2',
        '8',
    ),
    it('Pickup and delivery', 'service', '50.00', 'delivery', 'Amber'),
    it('Shoe cleaning', 'service', '120.00', 'shoe', 'Pink'),
    it('Soap bar', 'product', '18.00', 'soap', 'Amber', 'bar', '5', '22'),
    it('Stuffed toy wash', 'service', '80.00', 'toy', 'Tan'),
];
const wash = (tint: string) => {
    const [, light, dark] = COLORS.find((c) => c[0] === tint) ?? COLORS[0];
    return {
        light,
        dark,
        backgroundImage: `radial-gradient(circle at 25% 15%, ${light}, ${dark})`,
    };
};

function Drawing({
    kind,
    icon,
    tint,
    size,
}: {
    kind: string;
    icon: string;
    tint: string;
    size?: number;
}) {
    const { backgroundImage } = wash(tint);
    const [, light, dark] = COLORS.find((c) => c[0] === tint) ?? COLORS[0];
    const body = (ICONS[kind].find((i) => i[0] === icon) ?? ICONS[kind][0])[2]
        .replaceAll('@L', light)
        .replaceAll('@D', dark);
    return (
        <div
            aria-hidden
            className={cn(
                'aspect-square shrink-0 overflow-hidden rounded-md',
                !size && 'w-full',
            )}
            style={{ backgroundImage, width: size }}
        >
            <svg
                viewBox="0 0 100 100"
                className="size-full"
                dangerouslySetInnerHTML={{ __html: body }}
            />
        </div>
    );
}
const Shown = ({ item, size }: { item: Item; size?: number }) =>
    item.kind === 'washer' || item.kind === 'dryer' ? (
        <MachinePicture kind={item.kind} size={size} />
    ) : (
        <Drawing {...item} size={size} />
    );

function useWide() {
    const q = '(min-width: 821px)';
    const [wide, setWide] = useState(matchMedia(q).matches);
    useEffect(() => {
        const m = matchMedia(q);
        const f = () => setWide(m.matches);
        m.addEventListener('change', f);
        return () => m.removeEventListener('change', f);
    }, []);
    return wide;
}

/** shadcn's Dialog on a computer, its Sheet from the bottom on a phone. */
function FormOverlay({
    open,
    title,
    dirty,
    onClose,
    children,
    footer,
}: {
    open: boolean;
    title: string;
    dirty: boolean;
    onClose: () => void;
    children: React.ReactNode;
    footer: React.ReactNode;
}) {
    const wide = useWide();
    const [asking, setAsking] = useState(false);
    const content = useRef<HTMLDivElement>(null);
    const [opener] = useState(
        () => document.activeElement as HTMLElement | null,
    );
    const back = (e: Event) => {
        e.preventDefault();
        opener?.focus();
    };
    const leave = () => (dirty ? setAsking(true) : onClose());
    const P = wide
        ? {
              Root: Dialog,
              Header: DialogHeader,
              Title: DialogTitle,
              Footer: DialogFooter,
          }
        : {
              Root: Sheet,
              Header: SheetHeader,
              Title: SheetTitle,
              Footer: SheetFooter,
          };
    const inside = (
        <>
            <P.Header className="shrink-0 border-b px-6 py-5 pr-16 text-left phone:px-3.5 phone:py-4">
                <P.Title className="text-xl leading-tight font-bold wrap-anywhere">
                    {title}
                </P.Title>
            </P.Header>
            <div
                data-body
                className="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto overscroll-contain px-6 py-5 phone:px-3.5"
            >
                {children}
            </div>
            <P.Footer className="mt-0 shrink-0 flex-row justify-start gap-3 border-t px-6 py-4 sm:justify-start phone:px-3.5 phone:*:flex-1">
                {footer}
            </P.Footer>
        </>
    );
    return (
        <>
            <P.Root open={open} onOpenChange={(o) => !o && leave()}>
                {wide ? (
                    <DialogContent
                        onCloseAutoFocus={back}
                        aria-describedby={undefined}
                        className="flex max-h-[calc(100dvh-3rem)] flex-col gap-0 p-0 sm:max-w-xl"
                    >
                        {inside}
                    </DialogContent>
                ) : (
                    <SheetContent
                        onCloseAutoFocus={back}
                        ref={content}
                        side="bottom"
                        aria-describedby={undefined}
                        onOpenAutoFocus={(e) => {
                            e.preventDefault();
                            content.current?.focus();
                        }}
                        className="max-h-[92dvh] gap-0 rounded-t-2xl outline-none"
                    >
                        {inside}
                    </SheetContent>
                )}
            </P.Root>
            <AlertDialog open={open && asking} onOpenChange={setAsking}>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>
                            Throw away your changes?
                        </AlertDialogTitle>
                        <AlertDialogDescription>
                            What you changed in this form is not saved.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>Keep editing</AlertDialogCancel>
                        <AlertDialogAction
                            variant="destructive"
                            onClick={onClose}
                        >
                            Throw away
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </>
    );
}

function Pick({
    label,
    value,
    onChange,
    children,
    className,
}: {
    label: string;
    value: string;
    onChange: (v: string) => void;
    children: React.ReactNode;
    className: string;
}) {
    const id = `pick-${label}`;
    return (
        <div className="grid gap-2.5">
            <Label id={id}>{label}</Label>
            <ToggleGroup
                type="single"
                spacing={3}
                aria-labelledby={id}
                value={value}
                onValueChange={(v) => v && onChange(v)}
                className={cn('w-full', className)}
            >
                {children}
            </ToggleGroup>
        </div>
    );
}
const CHOSEN =
    'data-[state=on]:outline-3 data-[state=on]:outline-solid data-[state=on]:outline-offset-3 data-[state=on]:outline-foreground focus-visible:outline-3 focus-visible:outline-solid focus-visible:outline-offset-3 focus-visible:outline-ring';

function ItemForm({
    open,
    item,
    onSave,
    onClose,
}: {
    open: boolean;
    item: Item | null;
    onSave: (i: Item) => void;
    onClose: () => void;
}) {
    const [start] = useState(item ?? it('', 'washer', ''));
    const [data, setData] = useState(start);
    const [tried, setTried] = useState(false);
    const set = (part: Partial<Item>) => setData({ ...data, ...part });
    const errors = {
        name: tried && !data.name.trim() ? 'Give the item a name.' : undefined,
        price:
            tried && !/^\d+(\.\d{1,2})?$/.test(data.price)
                ? 'Enter a price, like 60 or 12.50.'
                : undefined,
    };
    const text = (key: 'name' | 'price' | 'unit' | 'low' | 'opening') => ({
        id: key,
        value: data[key],
        autoComplete: 'off',
        onChange: (e: React.ChangeEvent<HTMLInputElement>) =>
            set({ [key]: e.target.value }),
    });
    const save = () => {
        setTried(true);
        if (data.name.trim() && /^\d+(\.\d{1,2})?$/.test(data.price))
            onSave({
                ...data,
                price: Number(data.price).toFixed(2),
                hand: item ? data.hand : data.opening,
            });
    };
    const own = data.kind === 'service' || data.kind === 'product';
    const kind = (k: string) =>
        set({
            kind: k as Kind,
            icon: k === 'product' ? 'sachet' : 'stars',
            tint: k === 'product' ? 'Lime' : 'Teal',
        });
    return (
        <FormOverlay
            open={open}
            title={item ? `Edit ${item.name}` : 'Add item'}
            dirty={JSON.stringify(data) !== JSON.stringify(start)}
            onClose={onClose}
            footer={
                <>
                    <Button id="save" onClick={save}>
                        {item ? 'Save' : 'Add the item'}
                    </Button>
                    <Button variant="outline" onClick={onClose}>
                        Cancel
                    </Button>
                </>
            }
        >
            <div className="flex items-start gap-5 phone:gap-3">
                <div id="picture" className="w-40 shrink-0">
                    <Shown item={data} />
                </div>
                <div className="flex min-w-0 flex-1 flex-col gap-5">
                    <Field
                        label="Name"
                        placeholder="Like Wash"
                        error={errors.name}
                        {...text('name')}
                    />
                    <Field
                        label="Price"
                        placeholder="Like 12.50"
                        inputMode="decimal"
                        error={errors.price}
                        {...text('price')}
                    />
                </div>
            </div>
            {!item && (
                <Field id="kind" label="Sold for">
                    <Choice
                        id="kind"
                        value={data.kind}
                        onValueChange={kind}
                        options={Object.entries(KINDS).map(
                            ([value, label]) => ({
                                value,
                                label:
                                    value === 'service'
                                        ? 'Other service'
                                        : label,
                            }),
                        )}
                    />
                </Field>
            )}
            {data.kind === 'product' && (
                <div className="grid grid-cols-2 gap-5 phone:gap-3.5">
                    <Field
                        label="Sold by the"
                        hint="Like sachet or bottle."
                        {...text('unit')}
                    />
                    {!item && (
                        <Field
                            label="Units on the shelf now"
                            inputMode="numeric"
                            {...text('opening')}
                        />
                    )}
                    <div className={cn(!item && 'col-span-2')}>
                        <Field
                            label="Low at"
                            hint="Marked low at this many or fewer. Empty for no warning."
                            inputMode="numeric"
                            {...text('low')}
                        />
                    </div>
                </div>
            )}
            {own && (
                <>
                    <Pick
                        label="Icon"
                        value={data.icon}
                        onChange={(icon) => set({ icon })}
                        className="grid grid-cols-7 gap-3 p-1 phone:grid-cols-5"
                    >
                        {ICONS[data.kind].map(([key, name]) => (
                            <ToggleGroupItem
                                key={key}
                                value={key}
                                aria-label={name}
                                title={name}
                                className={cn('h-auto w-full p-0', CHOSEN)}
                            >
                                <Drawing
                                    kind={data.kind}
                                    icon={key}
                                    tint={data.tint}
                                />
                            </ToggleGroupItem>
                        ))}
                    </Pick>
                    <Pick
                        label="Color"
                        value={data.tint}
                        onChange={(tint) => set({ tint })}
                        className="flex flex-wrap gap-3 p-1"
                    >
                        {COLORS.map(([name]) => (
                            <ToggleGroupItem
                                key={name}
                                value={name}
                                aria-label={name}
                                title={name}
                                style={{
                                    backgroundImage: wash(name).backgroundImage,
                                }}
                                className={cn(
                                    'group size-11 rounded-full p-0 text-white hover:text-white data-[state=on]:text-white',
                                    CHOSEN,
                                )}
                            >
                                <CheckIcon className="size-5 opacity-0 drop-shadow-[0_0_2px_#000] group-data-[state=on]:opacity-100" />
                            </ToggleGroupItem>
                        ))}
                    </Pick>
                </>
            )}
            {item && (
                <p className="text-sm text-muted-foreground">
                    {KINDS[item.kind]} stays as it is. To sell it as another
                    kind, retire it and add a new item.
                </p>
            )}
        </FormOverlay>
    );
}

function Page() {
    const [items, setItems] = useState(START);
    const [form, setForm] = useState<{
        item: Item | null;
        open: boolean;
        turn: number;
    }>({ item: null, open: false, turn: 0 });
    const show = (item: Item | null) =>
        setForm({ item, open: true, turn: form.turn + 1 });
    const hide = () => setForm({ ...form, open: false });
    const save = (x: Item) => {
        setItems(
            form.item
                ? items.map((i) => (i.id === x.id ? x : i))
                : [...items, x],
        );
        hide();
    };
    return (
        <main className="mx-auto flex max-w-6xl flex-col gap-5 p-6 phone:p-4">
            <PageHeader
                label="Setup"
                title="Price list"
                picture={
                    <Mosaic of={[{ kind: 'washer' }, { kind: 'dryer' }]} />
                }
            >
                {items.length} items · A mock-up to try. Nothing here is saved.
            </PageHeader>
            <Button id="add" className="self-start" onClick={() => show(null)}>
                Add item
            </Button>
            <DataTable
                label="Price list"
                rows={items}
                rowKey={(i) => String(i.id)}
                columns={[
                    {
                        key: 'item',
                        label: 'Item',
                        cell: (i) => (
                            <Named
                                picture={<Shown item={i} size={42} />}
                                notes={i.hand && `${i.hand} on hand`}
                            >
                                {i.name}
                            </Named>
                        ),
                    },
                    { key: 'kind', label: 'Kind', cell: (i) => KINDS[i.kind] },
                    {
                        key: 'price',
                        label: 'Price',
                        align: 'end',
                        cell: (i) => (
                            <span data-price={i.name}>
                                ₱{i.price}
                                {i.unit && (
                                    <span className="block text-sm text-muted-foreground">
                                        per {i.unit}
                                    </span>
                                )}
                            </span>
                        ),
                    },
                    {
                        key: 'actions',
                        label: '',
                        cell: (i) => (
                            <div className="flex justify-end gap-2">
                                <Button
                                    variant="outline"
                                    aria-label={`Edit ${i.name}`}
                                    onClick={() => show(i)}
                                >
                                    Edit
                                </Button>
                                <Button variant="outline" disabled>
                                    Retire
                                </Button>
                            </div>
                        ),
                    },
                ]}
            />
            {form.turn > 0 && (
                <ItemForm
                    key={form.turn}
                    open={form.open}
                    item={form.item}
                    onSave={save}
                    onClose={hide}
                />
            )}
        </main>
    );
}
createRoot(document.getElementById('app')!).render(<Page />);
