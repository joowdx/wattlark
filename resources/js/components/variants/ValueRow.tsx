import {
    ArrowDownIcon,
    ArrowUpIcon,
    GripVerticalIcon,
    XIcon,
} from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Field as FieldRow, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import type { DraftValue } from '@/lib/variantDraft';

/** One value of an option: renamed in place, dragged or moved by its buttons, or removed. */
export default function ValueRow({
    id,
    label,
    value,
    isFirst,
    isLast,
    error,
    onRename,
    onMove,
    onRemove,
    onDrag,
    onDragOver,
}: {
    id: string;
    label: string;
    value: DraftValue;
    isFirst: boolean;
    isLast: boolean;
    error?: string;
    onRename: (name: string) => void;
    onMove: (by: -1 | 1) => void;
    onRemove: () => void;
    /** Whether it is being dragged. */
    onDrag: (on: boolean) => void;
    /** Another value is dragged over it. */
    onDragOver: () => void;
}) {
    return (
        <li
            onDragOver={(e) => {
                e.preventDefault();
                onDragOver();
            }}
            onDrop={(e) => e.preventDefault()}
        >
            <FieldRow
                data-invalid={error ? true : undefined}
                className="gap-1.5"
            >
                <div className="flex items-center gap-1">
                    <span
                        draggable
                        aria-hidden="true"
                        onDragStart={() => onDrag(true)}
                        onDragEnd={() => onDrag(false)}
                        className="-ml-1 cursor-grab py-3 text-muted-foreground phone:hidden"
                    >
                        <GripVerticalIcon className="size-5" />
                    </span>
                    <Input
                        id={id}
                        aria-label={label}
                        autoComplete="off"
                        value={value.name}
                        aria-invalid={error ? true : undefined}
                        aria-describedby={error ? `${id}-error` : undefined}
                        onChange={(e) => onRename(e.target.value)}
                        className="min-w-0 flex-1"
                    />
                    <Button
                        id={`${id}-up`}
                        type="button"
                        variant="ghost"
                        size="icon"
                        aria-label={`Move ${value.name} up`}
                        disabled={isFirst}
                        onClick={() => onMove(-1)}
                    >
                        <ArrowUpIcon />
                    </Button>
                    <Button
                        id={`${id}-down`}
                        type="button"
                        variant="ghost"
                        size="icon"
                        aria-label={`Move ${value.name} down`}
                        disabled={isLast}
                        onClick={() => onMove(1)}
                    >
                        <ArrowDownIcon />
                    </Button>
                    <Button
                        id={`${id}-remove`}
                        type="button"
                        variant="ghost"
                        size="icon"
                        aria-label={`Remove ${value.name}`}
                        onClick={onRemove}
                    >
                        <XIcon />
                    </Button>
                </div>
                <FieldError id={`${id}-error`} className="font-semibold">
                    {error}
                </FieldError>
            </FieldRow>
        </li>
    );
}
