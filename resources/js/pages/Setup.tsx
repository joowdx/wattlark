import { Form } from '@inertiajs/react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import { Button } from '@/components/ui/button';
import AuthLayout from '@/layouts/AuthLayout';
import { store } from '@/actions/App/Http/Controllers/Web/SetupController';

/**
 * First run (005 AS1-1, AS1-2): the owner account. Only the server machine itself gets the form;
 * from the shop network the page says where to go instead.
 */
export default function Setup({ loopback }: { loopback: boolean }) {
    if (!loopback) {
        return (
            <AuthLayout title="Set up Wattlark">
                <p className="text-[15px]">
                    The owner account is made on the server machine itself. Open
                    this page in a browser on the server machine, then sign in
                    from here.
                </p>
            </AuthLayout>
        );
    }

    return (
        <AuthLayout
            title="Set up Wattlark"
            description="Make the owner account. It signs in to every shop on this server."
        >
            <Form
                {...store.form()}
                resetOnError={['password', 'password_confirmation']}
                disableWhileProcessing
                className="flex flex-col gap-[18px]"
            >
                {({ errors, processing }) => (
                    <>
                        <FormError errors={errors} />
                        <Field
                            id="setup-login"
                            name="login"
                            label="Login"
                            autoComplete="username"
                            required
                            minLength={3}
                            maxLength={64}
                            error={errors.login}
                        />
                        <Field
                            id="setup-password"
                            name="password"
                            type="password"
                            label="Password"
                            autoComplete="new-password"
                            required
                            minLength={10}
                            hint="At least 10 characters."
                            error={errors.password}
                        />
                        <Field
                            id="setup-password2"
                            name="password_confirmation"
                            type="password"
                            label="Password again"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />
                        <Button
                            type="submit"
                            variant="default"
                            size="lg"
                            disabled={processing}
                            aria-busy={processing || undefined}
                        >
                            {processing
                                ? 'Setting up…'
                                : 'Make the owner account'}
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
