/** The units of a product, louder when they are few; nothing for what has none. */
export default function OnHand({
    left,
    low,
}: {
    left: number | null;
    low: boolean | null;
}) {
    if (left === null) {
        return null;
    }

    if (left <= 0) {
        return (
            <span className="text-sm font-semibold text-warning">
                None on hand
            </span>
        );
    }

    return low ? (
        <span className="text-sm font-semibold text-warning">
            {`Low · ${left} left`}
        </span>
    ) : (
        <span className="text-sm text-muted-foreground">{left} on hand</span>
    );
}
