import './app.css';
import { CheckIcon, EllipsisIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import Choice from '@/components/Choice';
import Field from '@/components/Field';
import Mosaic from '@/components/Mosaic';
import Named from '@/components/Named';
import ConfirmButton from '@/components/ConfirmButton';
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
import { Badge } from '@/components/ui/badge';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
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
    Item as Row,
    ItemActions,
    ItemContent,
    ItemDescription,
    ItemGroup,
    ItemMedia,
    ItemTitle,
} from './item';
import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
} from './table';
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
    retired?: boolean;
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

/** What the focus goes back to: a menu's own button when a menu item opened the form. */
function openerNow() {
    const active = document.activeElement as HTMLElement | null;
    const menu = active
        ?.closest('[role=menu]')
        ?.getAttribute('aria-labelledby');
    return menu ? document.getElementById(menu) : active;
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
    const [opener] = useState(openerNow);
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
                        className="grid grid-cols-[repeat(auto-fill,minmax(3.25rem,1fr))] gap-3 p-1"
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

type ListProps = {
    items: Item[];
    onEdit: (i: Item) => void;
    onRetire: (i: Item, retired: boolean) => void;
};
const RETIRE =
    'The counter stops offering it. Past sales keep it, and you can put it back on the list later.';
const SINCE = 'since 3 Dec';

/** A computer's list: a column for each fact, and every button in sight. */
function ItemTable({ items, onEdit, onRetire }: ListProps) {
    return (
        <Table aria-label="Price list">
            <TableHeader>
                <TableRow>
                    <TableHead>Item</TableHead>
                    <TableHead>Kind</TableHead>
                    <TableHead className="text-right">Price</TableHead>
                    <TableHead>
                        <span className="sr-only">Actions</span>
                    </TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                {items.map((i) => (
                    <TableRow key={i.id}>
                        <TableCell>
                            <Named
                                picture={<Shown item={i} size={42} />}
                                notes={i.hand && `${i.hand} on hand`}
                            >
                                <span className="flex items-center gap-2">
                                    {i.name}
                                    {i.retired && (
                                        <Badge variant="secondary">
                                            Retired
                                        </Badge>
                                    )}
                                </span>
                            </Named>
                        </TableCell>
                        <TableCell>{KINDS[i.kind]}</TableCell>
                        <TableCell className="text-right" data-price={i.name}>
                            ₱{i.price}
                            <span className="block text-sm text-muted-foreground">
                                {i.unit && `per ${i.unit}, `}
                                {SINCE}
                            </span>
                        </TableCell>
                        <TableCell>
                            <div className="flex justify-end gap-2">
                                <Button
                                    variant="outline"
                                    aria-label={`Edit ${i.name}`}
                                    onClick={() => onEdit(i)}
                                >
                                    Edit
                                </Button>
                                {i.retired ? (
                                    <Button
                                        variant="outline"
                                        onClick={() => onRetire(i, false)}
                                    >
                                        Put back
                                    </Button>
                                ) : (
                                    <ConfirmButton
                                        title={`Retire ${i.name}?`}
                                        description={RETIRE}
                                        confirmLabel="Retire"
                                        busyLabel="Retiring…"
                                        processing={false}
                                        variant="outline"
                                        onConfirm={() => onRetire(i, true)}
                                    >
                                        Retire
                                    </ConfirmButton>
                                )}
                            </div>
                        </TableCell>
                    </TableRow>
                ))}
            </TableBody>
        </Table>
    );
}

/** A phone's list: one line for each item, its price at the end and its buttons in a menu. */
function ItemRows({ items, onEdit, onRetire }: ListProps) {
    const [retiring, setRetiring] = useState<Item | null>(null);
    return (
        <>
            <ItemGroup aria-label="Price list">
                {items.map((i) => (
                    <Row
                        key={i.id}
                        role="listitem"
                        size="sm"
                        className="flex-nowrap gap-3 px-0 py-2"
                    >
                        <ItemMedia className="translate-y-0! self-center!">
                            <Shown item={i} size={48} />
                        </ItemMedia>
                        <ItemContent className="min-w-0 gap-0.5">
                            <ItemTitle className="wrap-anywhere">
                                {i.name}
                            </ItemTitle>
                            <ItemDescription>
                                {i.retired && 'Retired · '}
                                {KINDS[i.kind]}
                                {i.hand && ` · ${i.hand} on hand`}
                            </ItemDescription>
                        </ItemContent>
                        <ItemContent
                            className="gap-0.5 text-right"
                            data-price={i.name}
                        >
                            <span className="text-base font-semibold">
                                ₱{i.price}
                            </span>
                            {i.unit && (
                                <span className="text-sm text-muted-foreground">
                                    per {i.unit}
                                </span>
                            )}
                        </ItemContent>
                        <ItemActions className="-mr-2.5">
                            <DropdownMenu>
                                <DropdownMenuTrigger asChild>
                                    <Button
                                        variant="ghost"
                                        size="icon"
                                        aria-label={`Actions for ${i.name}`}
                                    >
                                        <EllipsisIcon className="size-5" />
                                    </Button>
                                </DropdownMenuTrigger>
                                <DropdownMenuContent
                                    align="end"
                                    className="min-w-48"
                                >
                                    <DropdownMenuLabel className="font-normal text-muted-foreground">
                                        ₱{i.price} {SINCE}
                                    </DropdownMenuLabel>
                                    <DropdownMenuGroup>
                                        <DropdownMenuItem
                                            className="min-h-11 text-base"
                                            onSelect={() => onEdit(i)}
                                        >
                                            Edit
                                        </DropdownMenuItem>
                                        <DropdownMenuItem
                                            className="min-h-11 text-base"
                                            onSelect={() =>
                                                i.retired
                                                    ? onRetire(i, false)
                                                    : setRetiring(i)
                                            }
                                        >
                                            {i.retired ? 'Put back' : 'Retire'}
                                        </DropdownMenuItem>
                                    </DropdownMenuGroup>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </ItemActions>
                    </Row>
                ))}
            </ItemGroup>
            <AlertDialog
                open={retiring !== null}
                onOpenChange={(o) => !o && setRetiring(null)}
            >
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>
                            Retire {retiring?.name}?
                        </AlertDialogTitle>
                        <AlertDialogDescription>
                            {RETIRE}
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>Cancel</AlertDialogCancel>
                        <AlertDialogAction
                            onClick={() => onRetire(retiring!, true)}
                        >
                            Retire
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </>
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
    const retire = (item: Item, retired: boolean) =>
        setItems(items.map((i) => (i.id === item.id ? { ...i, retired } : i)));
    const list = { items, onEdit: show, onRetire: retire };
    const wide = useWide();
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
            {wide ? <ItemTable {...list} /> : <ItemRows {...list} />}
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
