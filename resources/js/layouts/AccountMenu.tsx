import { router } from '@inertiajs/react';
import { LogOut } from 'lucide-react';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useInitials } from '@/hooks/use-initials';
import { ShopItems } from '@/layouts/ShopSwitcher';
import type { ShopChoice } from '@/layouts/ShopSwitcher';
import { logoutHref } from '@/lib/nav';

/** The round button at the top right: who is signed in, the shops on a phone, and Log out. */
export default function AccountMenu({
    username,
    ...choice
}: ShopChoice & { username: string }) {
    const logout = logoutHref();
    const initials = useInitials()(username);

    return (
        <DropdownMenu>
            <DropdownMenuTrigger
                aria-label={`Account: ${username}`}
                className="flex size-11 shrink-0 items-center justify-center rounded-full"
            >
                <span className="flex size-9 items-center justify-center rounded-full bg-primary text-sm font-bold text-primary-foreground">
                    {initials}
                </span>
            </DropdownMenuTrigger>
            <DropdownMenuContent className="min-w-58" align="end">
                <DropdownMenuLabel className="font-normal text-muted-foreground">
                    Signed in as {username}
                </DropdownMenuLabel>
                <ShopItems {...choice} className="hidden phone:flex" />
                {logout && (
                    <>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem onSelect={() => router.post(logout)}>
                            <LogOut />
                            Log out
                        </DropdownMenuItem>
                    </>
                )}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
