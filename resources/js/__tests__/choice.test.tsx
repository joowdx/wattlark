import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import Choice from '@/components/Choice';

// A long list (the time zones) is searched by typing, then picked with the keyboard or a tap.

afterEach(cleanup);

const zones = ['Asia/Kolkata', 'Asia/Manila', 'America/New_York', 'UTC'].map(
    (z) => ({ value: z, label: z }),
);

function renderZones() {
    render(
        <form>
            <Choice
                id="zone"
                name="time_zone"
                defaultValue="Asia/Manila"
                options={zones}
                searchable
            />
        </form>,
    );

    return document.querySelector<HTMLInputElement>('input[name=time_zone]')!;
}

/** Opens the list; the box to type in has the focus. */
function openList() {
    fireEvent.click(screen.getByRole('combobox'));

    return screen.getByRole('combobox', { name: 'Search' });
}

describe('Choice, searchable', () => {
    it('f016 AS4-7 narrows the list to what is typed, ignoring case and underscores', () => {
        renderZones();
        fireEvent.change(openList(), {
            target: { value: 'new york' },
        });

        const shown = screen.getAllByRole('option').map((o) => o.textContent);
        expect(shown).toEqual(['America/New_York']);
    });

    it('f016 AS4-7 picks the highlighted match with Enter and sends it with the form', () => {
        const hidden = renderZones();
        const search = openList();
        fireEvent.change(search, { target: { value: 'asia' } });
        fireEvent.keyDown(search, { key: 'ArrowDown' });
        fireEvent.keyDown(search, { key: 'Enter' });

        expect(hidden.value).toBe('Asia/Manila');
        expect(screen.queryByRole('listbox')).toBeNull();
        expect(screen.getByRole('combobox').textContent).toContain(
            'Asia/Manila',
        );
    });

    it('f016 AS4-7 picks an option by tapping it', () => {
        const hidden = renderZones();
        openList();
        fireEvent.click(screen.getByRole('option', { name: 'UTC' }));

        expect(hidden.value).toBe('UTC');
    });

    it('says so when nothing matches', () => {
        renderZones();
        fireEvent.change(openList(), {
            target: { value: 'atlantis' },
        });

        expect(screen.queryAllByRole('option')).toHaveLength(0);
        expect(screen.getByText('Nothing matches.')).toBeTruthy();
    });

    it('f016 AS4-7 opens at the zone it has, with every zone in the order given', () => {
        renderZones();
        openList();
        const options = screen.getAllByRole('option');

        expect(options.map((o) => o.textContent)).toEqual(
            zones.map((z) => z.label),
        );
        const at = options.find((o) => o.ariaSelected === 'true');
        expect(at?.textContent).toBe('Asia/Manila');
        expect(document.querySelector('[data-slot=command]')).toBeTruthy();
    });
});
