import { Form } from '@inertiajs/react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import { Button } from '@/components/ui/button';
import AuthLayout from '@/layouts/AuthLayout';
import { setup } from '@/lib/routes';

/**
 * First run (005 AS1-1, 023 US1): the owner account, from any machine. The code proves that who
 * fills this in can read the server's output.
 */
export default function Setup() {
    return (
        <AuthLayout
            title="Set up Wattlark"
            description="Make the owner account. It signs in to every shop on this server."
        >
            <Form
                {...setup.store.form()}
                resetOnError={['password', 'password_confirmation']}
                disableWhileProcessing
                className="flex flex-col gap-4 [&_input]:min-h-12.5"
            >
                {({ errors, processing }) => (
                    <>
                        <FormError errors={errors} />
                        <Field
                            id="setup-code"
                            name="setup_code"
                            label="Setup code"
                            autoComplete="off"
                            spellCheck={false}
                            hint="The server shows it in its output when it starts. Read it over SSH."
                            error={errors.setup_code}
                        />
                        <Field
                            id="setup-username"
                            name="username"
                            label="Username"
                            autoComplete="username"
                            error={errors.username}
                        />
                        <Field
                            id="setup-password"
                            name="password"
                            type="password"
                            label="Password"
                            autoComplete="new-password"
                            hint="At least 10 characters."
                            error={errors.password}
                        />
                        <Field
                            id="setup-password2"
                            name="password_confirmation"
                            type="password"
                            label="Password again"
                            autoComplete="new-password"
                            error={errors.password_confirmation}
                        />
                        <Button
                            type="submit"
                            className="mt-2 w-full"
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
