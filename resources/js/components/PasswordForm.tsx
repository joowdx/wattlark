import type { ComponentProps } from 'react';
import FormOverlay from '@/components/FormOverlay';
import { OverlayForm } from '@/components/OverlayForm';

/** Every field of a password, emptied when the form is refused. */
export const PASSWORDS = ['password', 'password_confirmation'];

/** A new password for one account, over the page. Its fields are the children. */
export default function PasswordForm({
    username,
    onClose,
    ...form
}: {
    username: string;
    onClose: () => void;
} & Pick<ComponentProps<typeof OverlayForm>, 'form' | 'children'>) {
    return (
        <FormOverlay title={`New password for ${username}`} onClose={onClose}>
            <OverlayForm
                {...form}
                save="Save the password"
                saving="Saving…"
                passwords={PASSWORDS}
            />
        </FormOverlay>
    );
}
