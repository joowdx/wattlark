/** Centavos as the server writes them: `₱1420.00`. */
export const moneyText = (minor: number) => `₱${(minor / 100).toFixed(2)}`;
