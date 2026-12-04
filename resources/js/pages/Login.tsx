import { Form } from '@inertiajs/react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import { Button } from '@/components/ui/button';
import AuthLayout from '@/layouts/AuthLayout';
import { store } from '@/actions/App/Http/Controllers/Web/LoginController';

/**
 * Sign in (005 US6). One message for a wrong login or a wrong password; after five failures in a
 * minute, a wait. `next` returns to the page that asked for sign-in.
 */
export default function Login({ next }: { next: string | null }) {
    return (
        <AuthLayout
            title="Sign in"
            description="Owner of the shops on this server."
        >
            <Form
                {...store.form()}
                resetOnError={['password']}
                disableWhileProcessing
                className="flex flex-col gap-[18px]"
            >
                {({ errors, processing }) => (
                    <>
                        <FormError errors={errors} />
                        {next && (
                            <input type="hidden" name="next" value={next} />
                        )}
                        <Field
                            id="login-login"
                            name="login"
                            label="Login"
                            autoComplete="username"
                            required
                            error={errors.login}
                        />
                        <Field
                            id="login-password"
                            name="password"
                            type="password"
                            label="Password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <Button
                            type="submit"
                            size="lg"
                            variant="default"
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
