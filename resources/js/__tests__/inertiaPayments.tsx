import type { InfiniteScrollRef, VisitOptions } from '@inertiajs/core';
import { useEffect, useImperativeHandle, useState } from 'react';
import type { ReactNode, Ref } from 'react';
import { PAID } from './takenPayments';

// Stands in for `@inertiajs/react` where payments are shown: what is sent is kept, and the test
// gives the answer.

type Data = Record<string, unknown>;

export const web = {
    sent: [] as { url: string; data: Data; options: VisitOptions }[],
    olderAsked: 0,
    nextPage: null as string | null,
    params: {} as VisitOptions,
    paymentsToCheck: 2,
};

export function resetWeb() {
    Object.assign(web, {
        sent: [],
        olderAsked: 0,
        nextPage: null,
        params: {},
        paymentsToCheck: 2,
    });
}

const send = (url: string, data: Data, options: VisitOptions = {}) =>
    void web.sent.push({ url, data, options });

export const router = {
    get: send,
    put: send,
    reload: (options: VisitOptions) => send('reload', {}, options),
};

export const usePage = () => ({
    url: '/',
    flash: {},
    scrollProps: { payments: { nextPage: web.nextPage } },
    props: {
        role: 'owner',
        owner: { id: 'u-liza', username: 'liza', role: 'owner' },
        currentShop: { id: 's1', time_zone: 'Asia/Manila', currency: 'PHP' },
        paymentsToCheck: web.paymentsToCheck,
        frame: { server_now_ms: PAID + 3_600_000 },
    },
});

export const useRemember = <T,>(initial: T) => useState(initial);

export const Link = ({
    href,
    children,
}: {
    href: string;
    children: ReactNode;
}) => <a href={href}>{children}</a>;

export function Form({
    action,
    options,
    onSuccess,
    children,
}: {
    action: string;
    options?: VisitOptions;
    onSuccess?: () => void;
    children: (state: object) => ReactNode;
}) {
    return (
        <form
            onSubmit={(e) => {
                e.preventDefault();
                send(
                    action,
                    Object.fromEntries(new FormData(e.currentTarget)),
                    options,
                );
                onSuccess?.();
            }}
        >
            {children({ errors: {}, processing: false })}
        </form>
    );
}

export function InfiniteScroll({
    ref,
    params = {},
    next,
    children,
}: {
    ref?: Ref<InfiniteScrollRef>;
    params?: VisitOptions;
    next: (state: { loading: boolean; hasMore: boolean }) => ReactNode;
    children: ReactNode;
}) {
    useEffect(() => {
        Object.assign(web, { params });
    });
    useImperativeHandle(ref, () => ({
        fetchNext: () => {
            web.olderAsked += 1;
        },
        fetchPrevious: () => {},
        hasNext: () => web.nextPage !== null,
        hasPrevious: () => false,
    }));

    return (
        <>
            {children}
            {next({ loading: false, hasMore: web.nextPage !== null })}
        </>
    );
}
