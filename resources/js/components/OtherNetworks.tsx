import { router } from '@inertiajs/react';
import { ChevronDown, X } from 'lucide-react';
import { useState } from 'react';
import Field from '@/components/Field';
import FormError from '@/components/FormError';
import type { FormErrors } from '@/components/FormError';
import { Button } from '@/components/ui/button';
import {
    Collapsible,
    CollapsibleContent,
    CollapsibleTrigger,
} from '@/components/ui/collapsible';
import {
    Item,
    ItemActions,
    ItemContent,
    ItemGroup,
} from '@/components/ui/item';
import { meterNetworks } from '@/lib/routes';

/** The networks that every scan searches because the owner added them (022 AS2-17). */
export default function OtherNetworks({
    shopId,
    networks,
    disabled,
    onAdded,
}: {
    shopId: string;
    networks: string[];
    disabled: boolean;
    /** There is another network to search. */
    onAdded: () => void;
}) {
    const [typed, setTyped] = useState('');
    const [saving, setSaving] = useState(false);
    const [errors, setErrors] = useState<FormErrors>({});
    const off = disabled || saving;
    const save = (all: string[], onSuccess?: () => void) =>
        router.put(
            meterNetworks.update.url(shopId),
            { networks: all },
            {
                preserveScroll: true,
                preserveState: true,
                onStart: () => {
                    setSaving(true);
                    setErrors({});
                },
                onSuccess,
                onError: setErrors,
                onFinish: () => setSaving(false),
            },
        );

    return (
        <Collapsible>
            <CollapsibleTrigger asChild>
                <Button variant="ghost" className="-ml-4">
                    Search another network
                    {networks.length > 0 && ` (${networks.length} added)`}
                    <ChevronDown aria-hidden="true" />
                </Button>
            </CollapsibleTrigger>
            <CollapsibleContent className="flex flex-col gap-3">
                {networks.length > 0 && (
                    <ItemGroup aria-label="Networks you added">
                        {networks.map((network) => (
                            <Item
                                key={network}
                                role="listitem"
                                size="sm"
                                className="px-0 py-1"
                            >
                                <ItemContent className="tabular-nums">
                                    {network}
                                </ItemContent>
                                <ItemActions>
                                    <Button
                                        variant="ghost"
                                        size="icon"
                                        aria-label={`Remove ${network}`}
                                        disabled={off}
                                        onClick={() =>
                                            save(
                                                networks.filter(
                                                    (n) => n !== network,
                                                ),
                                            )
                                        }
                                    >
                                        <X aria-hidden="true" />
                                    </Button>
                                </ItemActions>
                            </Item>
                        ))}
                    </ItemGroup>
                )}
                <FormError errors={errors} />
                <form
                    noValidate
                    className="flex flex-col items-start gap-3"
                    onSubmit={(e) => {
                        e.preventDefault();

                        if (!off && typed.trim() !== '') {
                            save([...networks, typed.trim()], () => {
                                setTyped('');
                                onAdded();
                            });
                        }
                    }}
                >
                    <Field
                        id="meter-network"
                        label="First three numbers of the network"
                        hint="As 10.20.5. You type it once: every scan searches it from then on."
                        inputMode="decimal"
                        autoComplete="off"
                        className="w-full"
                        value={typed}
                        onChange={(e) => setTyped(e.target.value)}
                        error={errors.networks}
                    />
                    <Button
                        type="submit"
                        variant="outline"
                        disabled={off || typed.trim() === ''}
                    >
                        Add and scan
                    </Button>
                </form>
            </CollapsibleContent>
        </Collapsible>
    );
}
