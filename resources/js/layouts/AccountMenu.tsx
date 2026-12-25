import { router } from '@inertiajs/react';
import { LogOut } from 'lucide-react';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useInitials } from '@/hooks/use-initials';
import { HIGHLIGHTS, useHighlight } from '@/hooks/useHighlight';
import type { Highlight } from '@/hooks/useHighlight';
import { ShopItems } from '@/layouts/ShopSwitcher';
import type { ShopChoice } from '@/layouts/ShopSwitcher';
import { logoutHref } from '@/lib/nav';

const LOOKS: Record<Highlight, { label: string; dot: string }> = {
    green: { label: 'Green', dot: 'bg-[#4ade80]' },
    amber: { label: 'Amber', dot: 'bg-[#ffc247]' },
    sky: { label: 'Sky', dot: 'bg-[#38cdf7]' },
};

/** The round button at the top right: who is signed in, the shops on a phone, the highlight and Log out. */
export default function AccountMenu({
    username,
    ...choice
}: ShopChoice & { username: string }) {
    const logout = logoutHref();
    const [highlight, setHighlight] = useHighlight();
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
                <DropdownMenuSeparator />
                <DropdownMenuLabel
                    id="highlight-label"
                    className="font-normal text-muted-foreground"
                >
                    Highlight
                </DropdownMenuLabel>
                <DropdownMenuRadioGroup
                    aria-labelledby="highlight-label"
                    value={highlight}
                    onValueChange={(next) => setHighlight(next as Highlight)}
                >
                    {HIGHLIGHTS.map((value) => (
                        <DropdownMenuRadioItem
                            key={value}
                            value={value}
                            className="min-h-11"
                            // The menu stays open, so the owner sees the colour change and can go back.
                            onSelect={(e) => e.preventDefault()}
                        >
                            <span
                                aria-hidden
                                className={`size-4 rounded-full ${LOOKS[value].dot}`}
                            />
                            {LOOKS[value].label}
                        </DropdownMenuRadioItem>
                    ))}
                </DropdownMenuRadioGroup>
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
