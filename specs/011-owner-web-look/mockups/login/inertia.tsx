import type { ComponentProps, ReactNode } from 'react';

// Stands for Inertia, which needs a server: nothing is sent.

export const usePage = () => ({ props: {}, flash: {}, url: '/login' });
export const Head = () => null;

export function Form({
    children,
    className,
}: Pick<ComponentProps<'form'>, 'className'> & {
    children: (state: { errors: object; processing: boolean }) => ReactNode;
}) {
    return (
        <form className={className} onSubmit={(e) => e.preventDefault()}>
            {children({ errors: {}, processing: false })}
        </form>
    );
}
