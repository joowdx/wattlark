import type { ComponentProps, ReactNode } from 'react';
import { shops } from '@/lib/routes';
import type { SharedProps } from '@/types';
import IconField from './IconField';
import { useLook } from './look';
import { frame, shopOf } from './shop';

// Stands for Inertia, which needs a server: nothing is sent.

export const Head = () => null;
export const Link = ({ children, ...link }: ComponentProps<'a'>) => (
    <a {...link} onClick={(e) => e.preventDefault()}>
        {children}
    </a>
);
export const router = {
    visit: (href: string) => dispatchEvent(new CustomEvent('visit', { detail: href })),
    reload: () => {},
    post: () => {},
};

export function usePage() {
    const { shops, currentId, said } = useLook();
    const props = {
        owner: { username: 'liza' },
        shops,
        currentShop: shopOf(shops.find((s) => s.id === currentId)!),
        banners: [],
        labels: { statuses: { running: 'Running', idle: 'Idle', door_open: 'Idle' } },
        frame,
    } as unknown as SharedProps;

    return { props, flash: { success: said }, url: '/setup' };
}

export function Form({
    children,
    className,
    action,
}: Pick<ComponentProps<'form'>, 'className'> & {
    action: string;
    children: (state: { errors: object; processing: boolean }) => ReactNode;
}) {
    const { currentId, icons, save } = useLook();
    const isShop = action === shops.update.form(currentId).action;

    return (
        <form
            className={className}
            noValidate
            onSubmit={(e) => {
                e.preventDefault();

                if (isShop) {
                    save();
                }
            }}
        >
            {isShop && <IconField key={icons[currentId]?.picture} />}
            {children({ errors: {}, processing: false })}
        </form>
    );
}
