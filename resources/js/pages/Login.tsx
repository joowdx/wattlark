import { Form } from '@inertiajs/react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import { Button } from '@/components/ui/button';
import AuthLayout from '@/layouts/AuthLayout';
import { sessions } from '@/lib/routes';
import type { ShopSummary } from '@/types';

/**
 * Sign in (005 US6). One message for a wrong username or a wrong password; after five failures
 * in a minute, a wait. The server returns to the page that asked for sign-in.
 */
export default function Login({
    shop,
}: {
    /** The server's only shop (020 US3). */
    shop: Pick<ShopSummary, 'name' | 'icon'> | null;
}) {
    const whose = shop?.icon
        ? 'this shop'
        : (shop?.name ?? 'the shops on this server');

    return (
        <AuthLayout
            shop={shop}
            title="Sign in"
            heading={
                <>
                    Your shop,
                    <br />
                    live.
                </>
            }
            description={`The owner of ${whose}. Counter staff use the Wattlark app.`}
        >
            <Form
                {...sessions.store.form()}
                resetOnError={['password']}
                disableWhileProcessing
                className="flex flex-col gap-4 [&_input]:min-h-12.5"
            >
                {({ errors, processing }) => (
                    <>
                        <FormError errors={errors} />
                        <Field
                            id="login-username"
                            name="username"
                            label="Username"
                            autoComplete="username"
                            error={errors.username}
                        />
                        <Field
                            id="login-password"
                            name="password"
                            type="password"
                            label="Password"
                            autoComplete="current-password"
                            error={errors.password}
                        />
                        <Button
                            type="submit"
                            className="mt-2 w-full"
                            disabled={processing}
                            aria-busy={processing || undefined}
                        >
                            {processing ? 'Signing in…' : 'Sign in'}
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
