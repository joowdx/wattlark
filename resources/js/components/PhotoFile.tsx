import type { Ref } from 'react';
import { Input } from '@/components/ui/input';

const KINDS = 'image/jpeg,image/png,image/webp,image/avif';

/** The file window for photos, or the camera of a small device; a button opens it by its `ref`. */
export default function PhotoFile({
    ref,
    label,
    multiple = false,
    onChoose,
}: {
    ref: Ref<HTMLInputElement>;
    label: string;
    multiple?: boolean;
    onChoose: (files: File[]) => void;
}) {
    return (
        // Without a name: the sale is sent with the fingerprints only.
        <Input
            ref={ref}
            type="file"
            accept={KINDS}
            capture="environment"
            multiple={multiple}
            aria-label={label}
            hidden
            onChange={(e) => {
                const files = [...(e.target.files ?? [])];
                // So that the same file can be chosen again.
                e.target.value = '';

                if (files.length > 0) {
                    onChoose(files);
                }
            }}
        />
    );
}
