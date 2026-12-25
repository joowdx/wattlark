import {
    cleanup,
    fireEvent,
    render,
    screen,
    within,
} from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import SaleMarks, { LineMarks } from '@/components/SaleMarks';
import type { Money, NoPhoto, PhotoState, SalePayment } from '@/types';

// What the owner sees of a sale's number and receipt (015 US8, contracts/owner-web.md "A sale").

afterEach(cleanup);

const peso = (minor: number): Money => ({
    minor,
    text: `₱${(minor / 100).toFixed(2)}`,
});

const read: SalePayment = {
    payment: 'method',
    method: { id: 'm-bpi', name: 'BPI' },
    reference: '0012345678901',
    ref_source: 'read',
    ref_read: null,
    photo: 'here',
    receipt_amount: null,
    old_details: false,
    deleted_method: false,
};

const cash: SalePayment = {
    payment: 'cash',
    method: null,
    reference: null,
    ref_source: null,
    ref_read: null,
    photo: 'none',
    receipt_amount: null,
    old_details: false,
    deleted_method: false,
};

const show = (sale: Partial<SalePayment>, brief = false) =>
    render(<SaleMarks sale={{ ...read, ...sale }} id="sale-1" brief={brief} />);

describe('the marks of a sale', () => {
    it('f015 AS8-8 opens the photo', () => {
        show({});
        expect(screen.queryByText('Typed')).toBeNull();
        expect(screen.queryByRole('img')).toBeNull();

        fireEvent.click(screen.getByRole('button', { name: 'Photo' }));

        const photo = within(screen.getByRole('dialog')).getByRole('img');
        expect(photo.getAttribute('src')).toBe('/sales/sale-1/photo');
    });

    it('f015 AS8-8 marks a typed number', () => {
        show({ ref_source: 'typed', photo: 'none' });
        expect(screen.getByText('Typed')).toBeTruthy();
        expect(screen.queryByText(/^Photo/)).toBeNull();
    });

    it('f015 AS8-4 says what was read when the number was corrected', () => {
        show({ ref_source: 'corrected', ref_read: '0012345678907' });
        expect(screen.getByText('Corrected, read 0012345678907')).toBeTruthy();
    });

    it('f015 AS8-5 says when the receipt has another amount', () => {
        show({ receipt_amount: peso(10_400) });
        expect(screen.getByText('Receipt says ₱104.00')).toBeTruthy();
    });

    it.each([false, true])(
        'f015 AS7-2 marks a sale made with old details, brief: %s',
        (brief) => {
            show({ old_details: true }, brief);
            expect(screen.getByText('Made with old details')).toBeTruthy();
        },
    );

    it.each([false, true])(
        'f015 AS9-8 marks a sale made with a deleted method, brief: %s',
        (brief) => {
            show({ deleted_method: true }, brief);
            expect(screen.getByText('Made with a deleted method')).toBeTruthy();
        },
    );

    it.each<[PhotoState, string]>([
        ['waiting', 'Photo not arrived yet'],
        ['missing', 'Photo missing'],
        ['erased', 'Photo erased after 90 days'],
    ])('f015 says why a photo is %s', (photo, text) => {
        show({ photo });
        expect(screen.getByText(text)).toBeTruthy();
        expect(screen.queryByRole('button')).toBeNull();
    });

    it('f015 AS8-8 a list shows only typed, photo and the amount', () => {
        show(
            {
                ref_source: 'corrected',
                ref_read: '0012345678907',
                receipt_amount: peso(10_400),
            },
            true,
        );
        expect(screen.getByRole('button', { name: 'Photo' })).toBeTruthy();
        expect(screen.getByText('Receipt says ₱104.00')).toBeTruthy();
        expect(screen.queryByText(/Corrected/)).toBeNull();

        cleanup();
        show({ photo: 'erased' }, true);
        expect(screen.queryByText(/Photo/)).toBeNull();
    });

    it('f015 shows nothing for cash', () => {
        const { container } = show(cash);
        expect(container.childElementCount).toBe(0);
    });
});

describe('the marks of a line', () => {
    const line = (no_photo: NoPhoto | null, parts: (NoPhoto | null)[] = []) =>
        render(
            <LineMarks
                line={{ no_photo, parts: parts.map((p) => ({ no_photo: p })) }}
            />,
        );

    it.each([
        ['camera', 'No photo: camera did not work'],
        ['space', 'No photo: tablet was full'],
        ['skipped', 'No photo: skipped'],
    ] as const)(
        'f021 AS2-8 say why a required photo is missing: %s',
        (reason, words) => {
            line(reason);
            expect(screen.getByText(words)).toBeTruthy();
            cleanup();
            line(null, [null, reason]);
            expect(screen.getByText(words)).toBeTruthy();
        },
    );

    it('f021 AS2-3 are not there when nothing is missing', () => {
        const { container } = line(null, [null]);
        expect(container.innerHTML).toBe('');
    });
});
