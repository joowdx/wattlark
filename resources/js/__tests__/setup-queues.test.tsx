import {
    act,
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Queues from '@/pages/Queues';
import type { QueueInUse } from '@/types';
import { inShop, queue, queueSteps, server, wideWindow } from './setupPages';

// Setup: the queues of the shop and their steps (028 US1, US5).

vi.mock('@inertiajs/react', async () => (await import('./setupPages')).inertia);

beforeEach(() => {
    inShop();
    vi.stubGlobal('matchMedia', wideWindow);
});
afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const SHOES = queue({
    id: 'shoes',
    name: 'Shoes',
    steps: queueSteps('To do', 'Cleaning', 'Drying'),
    services: [{ id: 's1', name: 'Shoe cleaning' }],
    orders: 3,
    step_orders: { Drying: 2, Cleaning: 1 },
});
const IRONING = queue({ id: 'ironing', name: 'Ironing' });

function show(...queues: QueueInUse[]) {
    const page = (now: QueueInUse[]) => <Queues queues={now} revision={7} />;
    const { rerender } = render(page(queues));

    return (...now: QueueInUse[]) => rerender(page(now));
}

const press = (name: string) =>
    fireEvent.click(screen.getByRole('button', { name }));
const names = () =>
    within(screen.getByRole('list', { name: 'Queues' }))
        .getAllByRole('list', { name: /^Steps of/ })
        .map((l) => l.getAttribute('aria-label')!.replace('Steps of ', ''));
const stepsOf = (name: string) =>
    within(screen.getByRole('list', { name: `Steps of ${name}` }))
        .getAllByRole('listitem')
        .map((s) => s.textContent);
const step = (no: number) =>
    screen.getByRole<HTMLInputElement>('textbox', { name: `Step ${no}` });
const steps = () =>
    screen
        .getAllByRole<HTMLInputElement>('textbox', { name: /^Step / })
        .map(({ value }) => value);
const write = (field: HTMLElement, value: string) =>
    fireEvent.change(field, { target: { value } });
const notes = () => screen.queryAllByRole('status').map((n) => n.textContent);

describe('the queues of the shop', () => {
    it('f028 AS1-1 Laundry is first and has no buttons, then each queue with its steps and services', () => {
        show(queue(), SHOES);

        expect(names()).toEqual(['Laundry', 'Services', 'Shoes']);
        expect(stepsOf('Laundry')).toEqual([
            'To wash',
            'Washing',
            'To dry',
            'Drying',
            'To fold and pack',
            'Ready',
            'Released',
        ]);
        expect(stepsOf('Services')).toEqual([
            'To do',
            'In progress',
            'Ready',
            'Released',
        ]);
        expect(
            screen.getByText('Always there. Its steps follow the machines.'),
        ).toBeTruthy();
        expect(screen.queryByRole('button', { name: /Laundry/ })).toBeNull();
        expect(screen.getByText('Shoe cleaning')).toBeTruthy();
        expect(
            screen.getByText(
                'No services yet. Choose it for a service under Prices.',
            ),
        ).toBeTruthy();
    });

    it('f028 AS1-3 a moved queue keeps the focus, is said aloud, and is sent in its new order', () => {
        const now = show(SHOES, IRONING);
        press('Move Shoes down');

        expect(names()).toEqual(['Laundry', 'Ironing', 'Shoes']);
        expect(server.to).toBe('/shops/shop-1/queues/order');
        expect(server.sent).toEqual({ queues: ['ironing', 'shoes'] });
        expect(screen.getByText('Shoes, now 2 of 2')).toBeTruthy();
        // It is the last one, so its other button has the focus.
        expect(document.activeElement).toBe(
            screen.getByRole('button', { name: 'Move Shoes up' }),
        );

        now(IRONING, SHOES);
        act(() => server.save({}));
        expect(names()).toEqual(['Laundry', 'Ironing', 'Shoes']);
    });

    it('f028 AS1-3 a move that is refused goes back and says why', () => {
        show(SHOES, IRONING);
        press('Move Ironing up');
        act(() =>
            server.refuse({
                _code: 'queues_changed',
                _form: 'The queues have changed.',
            }),
        );

        expect(names()).toEqual(['Laundry', 'Shoes', 'Ironing']);
        expect(screen.getByRole('alert').textContent).toBe(
            'The queues have changed.',
        );
    });
});

describe('the form of a queue', () => {
    it('f028 AS1-3 its steps are renamed, moved, added and removed', () => {
        show(SHOES);
        press('Edit Shoes');
        expect(steps()).toEqual(['To do', 'Cleaning', 'Drying']);

        press('Move Drying up');
        expect(steps()).toEqual(['To do', 'Drying', 'Cleaning']);
        expect(screen.getByText('Drying, now 1 of 2')).toBeTruthy();
        expect(document.activeElement).toBe(
            screen.getByRole('button', { name: 'Move Drying down' }),
        );

        press('Remove Cleaning');
        write(step(2), 'Airing');
        press('Add step');
        expect(document.activeElement).toBe(step(3));
        write(step(3), 'Checking');
        write(screen.getByRole('textbox', { name: 'Name' }), 'Shoe care');
        press('Save');

        expect(server.to).toBe('/queues/shoes');
        expect(server.sent).toEqual({
            name: 'Shoe care',
            steps: [
                { id: 'To do', name: 'To do' },
                { id: 'Drying', name: 'Airing' },
                { name: 'Checking' },
            ],
            removed: [{ id: 'Cleaning', orders: 1 }],
            revision: 7,
        });
        act(() => server.save({}));
        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it('f028 AS1-4 the first step can only be renamed, and Ready and Released not at all', () => {
        show(SHOES);
        press('Edit Shoes');

        for (const does of [
            'Move To do up',
            'Move To do down',
            'Remove To do',
        ]) {
            expect(screen.queryByRole('button', { name: does })).toBeNull();
        }

        for (const name of ['Ready', 'Released']) {
            expect(
                screen.getByRole<HTMLInputElement>('textbox', { name })
                    .disabled,
            ).toBe(true);
        }

        write(step(1), 'Received');
        expect(steps()).toEqual(['Received', 'Cleaning', 'Drying']);
    });

    it('f028 AS1-4 five own steps are the most', () => {
        show(IRONING);
        press('Edit Ironing');
        const add = screen.getByRole<HTMLButtonElement>('button', {
            name: 'Add step',
        });

        for (let own = 1; own < 5; own++) {
            expect(add.disabled).toBe(false);
            fireEvent.click(add);
        }

        expect(add.disabled).toBe(true);
        expect(screen.getByText('Five is the most.')).toBeTruthy();
    });

    it('f028 AS1-5 a new one starts with To do and In progress', () => {
        show(SHOES);
        press('Add queue');
        expect(steps()).toEqual(['To do', 'In progress']);
        press('Remove In progress');
        write(screen.getByRole('textbox', { name: 'Name' }), 'Ironing');
        press('Save');

        expect(server.to).toBe('/shops/shop-1/queues');
        expect(server.sent).toEqual({
            name: 'Ironing',
            steps: [{ name: 'To do' }],
        });
    });

    it('f028 AS1-6 a refused name is said at its field, also at a step that moved since', () => {
        show(SHOES);
        press('Edit Shoes');
        press('Save');
        act(() =>
            server.refuse({
                name: 'There is already a queue named Shoes.',
                'steps.2.name': 'This queue has that step already.',
            }),
        );
        press('Move Drying up');

        const says = (field: HTMLElement) =>
            document.getElementById(`${field.id}-error`)?.textContent;
        expect(says(screen.getByRole('textbox', { name: 'Name' }))).toBe(
            'There is already a queue named Shoes.',
        );
        expect(step(2).value).toBe('Drying');
        expect(says(step(2))).toBe('This queue has that step already.');
        expect(step(3).getAttribute('aria-invalid')).toBeNull();
    });

    it('f028 AS1-3 asks before it is left with changes', () => {
        show(SHOES);
        press('Edit Shoes');
        press('Move Drying up');
        fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });

        expect(screen.getByRole('alertdialog')).toBeTruthy();
        expect(screen.getByRole('dialog', { hidden: true })).toBeTruthy();
    });

    it('f028 AS5-1 says how many orders a removed step has and where they go', () => {
        const now = show(SHOES);
        press('Edit Shoes');
        press('Remove Drying');
        expect(notes()).toEqual([
            '2 orders are in Drying. They go back to Cleaning.',
        ]);

        // Under the name that the step before it has now.
        write(step(2), 'Scrubbing');
        expect(notes()).toEqual([
            '2 orders are in Drying. They go back to Scrubbing.',
        ]);

        press('Remove Scrubbing');
        expect(notes()).toEqual([
            '1 order is in Cleaning. It goes back to To do.',
            '2 orders are in Drying. They go back to To do.',
        ]);

        // Another order went there meanwhile: the owner is told, and that number is sent.
        now({ ...SHOES, step_orders: { Drying: 3 } });
        expect(notes()).toEqual([
            '3 orders are in Drying. They go back to To do.',
        ]);
        press('Save');
        expect(server.sent).toMatchObject({
            removed: [
                { id: 'Cleaning', orders: 0 },
                { id: 'Drying', orders: 3 },
            ],
        });
    });
});

describe('removing a queue', () => {
    const question = () => within(screen.getByRole('alertdialog'));

    it('f028 AS5-3 one that is needed stays, and says why and where to go', () => {
        show(SHOES);
        press('Remove Shoes');

        expect(question().getByText('Shoes is still used')).toBeTruthy();
        expect(
            question().getByText(
                'Shoe cleaning goes to this queue. Choose another one under Prices first. 3 orders are in it. Release them first.',
            ),
        ).toBeTruthy();
        expect(
            question()
                .getAllByRole('link')
                .map((l) => [l.textContent, l.getAttribute('href')]),
        ).toEqual([
            ['Open Prices', '/shops/shop-1/prices'],
            ['Open Queue', '/shops/shop-1/queue?in=shoes'],
        ]);
        expect(question().queryByRole('button', { name: 'Remove' })).toBeNull();
    });

    it('f028 AS5-3 one that nothing needs is removed, unless the server says otherwise', () => {
        show(IRONING);
        press('Remove Ironing');
        expect(
            question().getByText('Its old orders stay as they are.'),
        ).toBeTruthy();
        fireEvent.click(question().getByRole('button', { name: 'Remove' }));
        expect(server.to).toBe('/queues/ironing');

        act(() => server.refuse({ queue: 'Ironing goes to it.' }));
        expect(question().getByRole('alert').textContent).toBe(
            'Ironing goes to it.',
        );
    });
});
