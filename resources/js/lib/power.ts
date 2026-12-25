// How the screens write what a meter reads.

/** "1,186 W" */
export const wattsText = (watts: number) =>
    `${Math.round(watts).toLocaleString('en-US')} W`;

/** "228.1 V · 5.20 A", with only what the meter gave. */
export const electricalText = (volts?: number | null, amps?: number | null) =>
    [
        volts != null && `${volts.toFixed(1)} V`,
        amps != null && `${amps.toFixed(2)} A`,
    ]
        .filter(Boolean)
        .join(' · ');
