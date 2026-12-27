import { act, cleanup, renderHook } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { useSaleLines } from '@/hooks/useSaleLines';
import { costMinor, less, more, tap, tileOf } from '@/lib/addOns';
import type { At } from '@/lib/addOns';
import { startingAsks } from '@/lib/asks';
import type { CounterItem } from '@/types';
import examples from '../../../tests/fixtures/add_ons.json';

// What a tap on an add-on does, and what a sale at the Counter keeps of it (024 US2).

afterEach(cleanup);

type Do = { tap?: number | string; more?: number; less?: number };

/** The place from 0 of a single item counted from 1. */
const place = (at: number | string): At =>
    typeof at === 'number' ? at - 1 : 'all';

describe('the shared examples of add-ons', () => {
    it.each(examples.cases)('f024 AS2-14 $name', (c) => {
        const limits = {
            oneOnly: c.one_only,
            onHand: c.on_hand,
            elsewhere: c.elsewhere,
            rowsElsewhere: c.rows_elsewhere,
        };
        const to: Do = c.do;
        const done =
            to.tap !== undefined
                ? tap(c.has, place(to.tap), limits)
                : to.more !== undefined
                  ? more(c.has, to.more - 1, limits)
                  : { has: less(c.has, to.less! - 1), says: null };
        expect(done).toEqual({ has: c.after, says: c.says });
    });

    it.each(examples.tiles)('f024 AS2-15 $name', ({ has, at, on, have }) => {
        expect(tileOf(has, place(at))).toEqual({ on, have });
    });

    it.each(examples.costs)('f024 AS2-13 $name', ({ taken, total_minor }) => {
        expect(costMinor(taken)).toBe(total_minor);
    });
});

const item = (
    id: string,
    kind: CounterItem['kind'],
    name: string,
    minor: number,
    more: Partial<CounterItem> = {},
): CounterItem => ({
    id,
    kind,
    name,
    price: { minor, text: '' },
    ...startingAsks(kind),
    tracked: false,
    icon: null,
    colour: null,
    unit: null,
    on_hand: null,
    low: null,
    ...more,
});
const offered = (...ids: string[]) => ids.map((id) => ({ id, not_for: [] }));
const DEEP = item('deep', 'service', 'Deep Cleaning', 35_000, {
    add_ons: offered('rush', 'laces'),
});
const RUSH = item('rush', 'service', 'Rush Service', 15_000, {
    one_only: true,
    tracked: true,
    asks_name: 'required',
});
const LACES = item('laces', 'product', 'Laces', 5_000, { on_hand: 5 });

const sale = (items = [DEEP, RUSH, LACES]) =>
    renderHook(({ items }) => useSaleLines(items), {
        initialProps: { items },
    });
type Sale = ReturnType<typeof sale>['result'];

describe('the add-ons of a sale at the Counter', () => {
    const three = (items?: CounterItem[]) => {
        const hook = sale(items);
        act(() => hook.result.current.add(DEEP));
        act(() =>
            hook.result.current.setQuantity(hook.result.current.lines[0], '3'),
        );

        return hook;
    };
    const give = (result: Sale, of: CounterItem, has: number[]) =>
        act(() => result.current.setAddOn(result.current.lines[0], of, has));

    it('f024 AS2-13 cost, ask and are followed as if sold alone', () => {
        const { result } = three();
        expect(result.current.makesOrder).toBe(false);
        give(result, RUSH, [0, 1, 0]);
        give(result, LACES, [2, 0, 0]);
        expect(result.current.totalMinor).toBe(3 * 35_000 + 15_000 + 10_000);
        expect(result.current.makesOrder).toBe(true);
        expect(result.current.asksName).toBe('required');
        expect(result.current.sent().lines[0]).toEqual({
            item_id: 'deep',
            quantity: 3,
            shown_minor: 35_000,
            add_ons: [
                {
                    piece: 1,
                    item_id: 'laces',
                    quantity: 2,
                    shown_minor: 5_000,
                    tracked: false,
                    asks_photo: 'no',
                    asks_name: 'no',
                },
                {
                    piece: 2,
                    item_id: 'rush',
                    quantity: 1,
                    shown_minor: 15_000,
                    tracked: true,
                    asks_photo: 'no',
                    asks_name: 'required',
                },
            ],
        });
    });

    it('f024 AS2-16 count their units with all else in the sale', () => {
        const { result } = three([{ ...DEEP }, RUSH, LACES]);
        act(() => result.current.add(LACES));
        give(result, LACES, [2, 0, 0]);
        const [deep, laces] = result.current.lines;
        expect(result.current.addOnLimits(deep, LACES)).toEqual({
            oneOnly: false,
            onHand: 5,
            elsewhere: 1,
            rowsElsewhere: 0,
        });
        expect(result.current.hasMore(laces)).toBe(true);
        give(result, LACES, [4, 0, 0]);
        expect(result.current.hasMore(result.current.lines[1])).toBe(false);
        expect(result.current.shortage).toBeNull();
        give(result, LACES, [5, 0, 0]);
        expect(result.current.shortage).toBe('Only 5 Laces left');
    });

    it('f024 AS2-14 count their rows in the whole sale', () => {
        const { result } = three();
        give(result, RUSH, [1, 1, 0]);
        give(result, LACES, [2, 0, 0]);
        const [line] = result.current.lines;
        expect(result.current.addOnLimits(line, LACES).rowsElsewhere).toBe(2);
        expect(result.current.addOnLimits(line, RUSH).rowsElsewhere).toBe(1);
    });

    it('f024 AS2-17 stay with their single item while others go', () => {
        const { result } = three();
        give(result, RUSH, [0, 1, 0]);
        act(() => result.current.takeOff(result.current.lines[0], 0));
        expect(result.current.lines[0].addOns).toMatchObject([
            { piece: 1, quantity: 1 },
        ]);
    });

    it('f024 AS2-13 follow the prices: what is not offered goes, and One only leaves one', () => {
        const { result, rerender } = three();
        give(result, RUSH, [1, 0, 0]);
        give(result, LACES, [3, 0, 0]);
        rerender({
            items: [
                { ...DEEP, add_ons: offered('laces') },
                RUSH,
                {
                    ...LACES,
                    one_only: true,
                    price: { minor: 6_000, text: '' },
                },
            ],
        });
        expect(result.current.totalMinor).toBe(3 * 35_000 + 6_000);
        expect(result.current.sent().lines[0].add_ons).toMatchObject([
            { item_id: 'laces', quantity: 1, shown_minor: 6_000 },
        ]);
    });
});
