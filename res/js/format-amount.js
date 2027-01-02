/**
 * Show a yen amount the same way on every screen: "¥1,234", and "-¥1,234"
 * for a negative amount, with the sign before the currency symbol
 * (latent-audit L12). Uses the ja-JP grouping.
 *
 * Each screen used to carry its own copy, and the copies disagreed: one
 * printed "¥-1,234", one left out "¥" and one kept the minus sign outside
 * the absolute value.
 *
 * @param {number} amount - amount in yen
 * @returns {string}
 */
export function formatAmount(amount) {
    const formatted = '¥' + Math.abs(amount).toLocaleString('ja-JP');
    return amount < 0 ? `-${formatted}` : formatted;
}
