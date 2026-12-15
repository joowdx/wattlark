import { Form, usePage } from '@inertiajs/react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import ShiftSummary from '@/components/ShiftSummary';
import { Button } from '@/components/ui/button';
import AuthLayout from '@/layouts/AuthLayout';
import { sessions } from '@/lib/routes';
import type { Flash } from '@/types';

/**
 * Sign in (005 US6); after an attendant closes a shift, its summary (003 AS1-5). One message for a wrong username or a wrong password; after five failures in a
 * minute, a wait. The server returns to the page that asked for sign-in.
 */
export default function Login() {
    const { closing, closing_zone } = usePage().flash as Flash;

    return (
        <AuthLayout
            title="Sign in"
            description="The owner of the shops on this server. Counter staff use the Wattlark app."
        >
            {closing && (
                <ShiftSummary
                    shift={closing}
                    tz={closing_zone ?? 'UTC'}
                    title="Shift closed"
                />
            )}
            <Form
                {...sessions.store.form()}
                resetOnError={['password']}
                disableWhileProcessing
                className="flex flex-col gap-6"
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
