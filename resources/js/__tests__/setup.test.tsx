import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import Setup from '@/pages/Setup';

// First-time setup is the same form on every machine, and it asks for the code from the server's
// output (023 contracts/setup.md "Page").

const { errors } = vi.hoisted(() => ({
    errors: {} as Record<string, string>,
}));

vi.mock('@inertiajs/react', async () => {
    const { inertia } = await import('./setupPages');

    return {
        ...inertia,
        Form: ({
            children,
        }: {
            children: (state: object) => React.ReactNode;
        }) => <form>{children({ errors, processing: false })}</form>,
    };
});

afterEach(() => {
    cleanup();
    delete errors.setup_code;
});

/** What is said under the field. */
const under = (field: HTMLElement) =>
    (field.getAttribute('aria-describedby') ?? '')
        .split(' ')
        .map((id) => document.getElementById(id)?.textContent)
        .join(' ');

describe('first-time setup', () => {
    it('f023 AS1-1 asks for the code first, then for the account', () => {
        render(<Setup />);

        const labels = [...document.querySelectorAll('label')].map(
            (label) => label.textContent,
        );
        expect(labels).toEqual([
            'Setup code',
            'Username',
            'Password',
            'Password again',
        ]);
    });

    it('f023 AS1-5 says nothing about using the server machine', () => {
        render(<Setup />);

        expect(document.body.textContent).not.toMatch(/server machine/i);
    });

    it('f023 AS2-2 says where the code is found', () => {
        render(<Setup />);

        const code = screen.getByLabelText('Setup code');
        expect(under(code)).toBe(
            'The server shows it in its output when it starts. Read it over SSH.',
        );
        expect(code.getAttribute('autocomplete')).toBe('off');
    });

    it('f023 AS2-2 shows a refused code under its field', () => {
        errors.setup_code = 'refused';
        render(<Setup />);

        const code = screen.getByLabelText('Setup code');
        expect(code.getAttribute('aria-invalid')).toBe('true');
        expect(under(code)).toContain('refused');
    });
});
