/**
 * format-amount.js — the one yen format every screen shares.
 */

const { formatAmount } = await import('../../res/js/format-amount.js');

describe('formatAmount', () => {
    test('should show ¥ and commas when the amount is 1000 or more', () => {
        expect(formatAmount(1234567)).toBe('¥1,234,567');
    });

    test('should show ¥0 when the amount is 0', () => {
        expect(formatAmount(0)).toBe('¥0');
    });

    test('should put the minus sign before ¥ when the amount is negative', () => {
        expect(formatAmount(-1234)).toBe('-¥1,234');
    });
});
