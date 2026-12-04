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

describe('Choice, searchable', () => {
    it('narrows the list to what is typed, ignoring case and underscores', () => {
        renderZones();
        fireEvent.click(screen.getByRole('combobox'));
        fireEvent.change(screen.getByRole('searchbox'), {
            target: { value: 'new york' },
        });

        const shown = screen.getAllByRole('option').map((o) => o.textContent);
        expect(shown).toEqual(['America/New_York']);
    });

    it('picks the highlighted match with Enter and sends it with the form', () => {
        const hidden = renderZones();
        fireEvent.click(screen.getByRole('combobox'));
        const search = screen.getByRole('searchbox');
        fireEvent.change(search, { target: { value: 'asia' } });
        fireEvent.keyDown(search, { key: 'ArrowDown' });
        fireEvent.keyDown(search, { key: 'Enter' });

        expect(hidden.value).toBe('Asia/Manila');
        expect(screen.queryByRole('listbox')).toBeNull();
        expect(screen.getByRole('combobox').textContent).toContain(
            'Asia/Manila',
        );
    });

    it('picks an option by tapping it', () => {
        const hidden = renderZones();
        fireEvent.click(screen.getByRole('combobox'));
        fireEvent.click(screen.getByRole('option', { name: 'UTC' }));

        expect(hidden.value).toBe('UTC');
    });

    it('says so when nothing matches', () => {
        renderZones();
        fireEvent.click(screen.getByRole('combobox'));
        fireEvent.change(screen.getByRole('searchbox'), {
            target: { value: 'atlantis' },
        });

        expect(screen.queryAllByRole('option')).toHaveLength(0);
        expect(screen.getByText('Nothing matches.')).toBeTruthy();
    });
});
