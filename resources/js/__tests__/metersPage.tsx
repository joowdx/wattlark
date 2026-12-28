import { act, fireEvent, render, screen, within } from '@testing-library/react';
import type { ComponentProps } from 'react';
import Meters from '@/pages/Meters';
import type { FoundMeter } from '@/types';
import { server } from './setupPages';

// What the tests of Setup › Meters share: the page, and what its owner does on it.

export type MetersProps = ComponentProps<typeof Meters>;

const NOW = 1_800_000_000_000;

export const metersPage = (props: Partial<MetersProps> = {}) => (
    <Meters
        meters={[]}
        accounts={[]}
        machines={[]}
        supported={[
            { maker: 'Shelly', model: 'Pro EM', tried: false },
            { maker: 'Tapo', model: 'P110M', tried: true },
        ]}
        networks={[]}
        server_now_ms={NOW}
        threshold_ms={10_000}
        {...props}
    />
);

export const show = (props?: Partial<MetersProps>) => render(metersPage(props));

/** A reading that is not old. */
export const reads = (power_w: number) => ({ ts_ms: NOW, power_w });

export const button = (name: string | RegExp) =>
    screen.queryByRole<HTMLButtonElement>('button', { name });
export const press = (name: string | RegExp) =>
    fireEvent.click(screen.getByRole('button', { name }));
export const dialog = (name?: string) => screen.getByRole('dialog', { name });
export const said = () => screen.getByRole('dialog').textContent;
export const type = (label: string, value: string) =>
    fireEvent.change(screen.getByLabelText(label), { target: { value } });

/** jsdom lacks what the lists of Radix ask of an element. */
export function openLists() {
    Element.prototype.hasPointerCapture ??= () => false;
    Element.prototype.scrollIntoView ??= () => {};
}
export function choices(label: string) {
    fireEvent.keyDown(screen.getByRole('combobox', { name: label }), {
        key: 'ArrowDown',
    });

    return screen.getAllByRole('option').map((o) => o.textContent);
}
export function choose(label: string, option: string) {
    choices(label);
    fireEvent.keyDown(screen.getByRole('option', { name: option }), {
        key: 'Enter',
    });
}

/** The server answers a scan, or a form. */
export const answer = (found: FoundMeter[]) =>
    act(() => server.save({ scan: { found } }));
export const refuse = (errors: Record<string, string>) =>
    act(() => server.refuse(errors));

/** A row of the list of meters found. */
export const foundRow = (mac: string) =>
    within(document.querySelector<HTMLElement>(`[data-mac="${mac}"]`)!);
