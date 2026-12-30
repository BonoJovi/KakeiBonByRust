import {
    createMockInvoke,
    createMockSessionUser,
    createMockI18n,
    setInputValue,
    clickButton,
    getTableData,
    isVisible,
    waitFor,
    setupMonthlyAggregationDOM
} from './aggregation-test-helpers.js';

describe('Monthly Aggregation Tests', () => {
    let originalInvoke;
    let mockInvoke;

    beforeEach(() => {
        // Setup DOM
        setupMonthlyAggregationDOM();
        
        // Setup mock
        mockInvoke = createMockInvoke();
        originalInvoke = window.__TAURI__?.core?.invoke;
        
        if (!window.__TAURI__) window.__TAURI__ = {};
        if (!window.__TAURI__.core) window.__TAURI__.core = {};
        window.__TAURI__.core.invoke = mockInvoke;
    });

    afterEach(() => {
        // Restore original
        if (originalInvoke) {
            window.__TAURI__.core.invoke = originalInvoke;
        }
        // Clean up DOM
        document.body.innerHTML = '';
    });

    describe('UI Initialization', () => {
        it('should show the current year in the year input when the screen opens', () => {
            const yearInput = document.querySelector('#year');
            expect(yearInput).toBeTruthy();
            
            const currentYear = new Date().getFullYear();
            expect(parseInt(yearInput.value)).toBe(currentYear);
        });

        it('should show the current month in the month select when the screen opens', () => {
            const monthSelect = document.querySelector('#month');
            expect(monthSelect).toBeTruthy();
            
            const currentMonth = new Date().getMonth() + 1;
            expect(parseInt(monthSelect.value)).toBe(currentMonth);
        });

        it('should show the group-by select set to category1 when the screen opens', () => {
            const groupBySelect = document.querySelector('#group-by');
            expect(groupBySelect).toBeTruthy();
            expect(groupBySelect.value).toBe('category1');
        });

        it('should show the Execute button when the screen opens', () => {
            const executeBtn = document.querySelector('#execute-btn');
            expect(executeBtn).toBeTruthy();
            expect(executeBtn.textContent).toContain('Execute');
        });
    });

    describe('Year Input Validation', () => {
        it('should show no error when the year is 2024', async () => {
            setInputValue('#year', '2024');
            clickButton('#execute-btn');
            
            await waitFor(100);
            
            const errorMessage = document.querySelector('.message.error');
            expect(errorMessage === null || !isVisible(".message.error")).toBe(true);
        });

        it('should show an error when the year is below 1900', async () => {
            setInputValue('#year', '1899');
            clickButton('#execute-btn');
            
            await waitFor(100);
            
            const errorMessage = document.querySelector('.message.error');
            expect(errorMessage).toBeTruthy();
            expect(errorMessage.textContent).toContain('year');
        });

        it('should show an error when the year is above 2100', async () => {
            setInputValue('#year', '2101');
            clickButton('#execute-btn');
            
            await waitFor(100);
            
            const errorMessage = document.querySelector('.message.error');
            expect(errorMessage).toBeTruthy();
            expect(errorMessage.textContent).toContain('year');
        });

        it('should show no error when the year is 1900 (lower bound)', async () => {
            setInputValue('#year', '1900');
            setInputValue('#month', '1');
            clickButton('#execute-btn');
            
            await waitFor(100);
            
            const errorMessage = document.querySelector('.message.error');
            // 1900 is not future date, should be accepted
            expect(errorMessage === null || !isVisible(".message.error")).toBe(true);
        });

        it('should keep the year when it is set to 2100 (upper bound)', () => {
            // Only test that input accepts 2100, don't execute
            // (2100 is future date and would be rejected by future date validation)
            setInputValue('#year', '2100');
            
            const yearInput = document.querySelector('#year');
            expect(parseInt(yearInput.value)).toBe(2100);
        });
    });

    describe('Month Selection', () => {
        it('should show no error when each month from 1 to 12 is chosen', async () => {
            // Use a past year to avoid "future date" validation errors
            setInputValue('#year', '2024');

            for (let month = 1; month <= 12; month++) {
                setInputValue('#month', month.toString());
                clickButton('#execute-btn');

                await waitFor(50);

                const errorMessage = document.querySelector('.message.error');
                expect(errorMessage === null || !isVisible(".message.error")).toBe(true);
            }
        });
    });

    describe('Year Spinner Buttons', () => {
        it.skip('should add one year when the up button is clicked', () => {
            // TODO: Implement in future patch release
            setInputValue('#year', '2024');
            const initialYear = parseInt(document.querySelector('#year').value);
            
            clickButton('#year-up');
            
            const newYear = parseInt(document.querySelector('#year').value);
            expect(newYear).toBe(initialYear + 1);
        });

        it.skip('should subtract one year when the down button is clicked', () => {
            // TODO: Implement in future patch release
            setInputValue('#year', '2024');
            const initialYear = parseInt(document.querySelector('#year').value);
            
            clickButton('#year-down');
            
            const newYear = parseInt(document.querySelector('#year').value);
            expect(newYear).toBe(initialYear - 1);
        });

        it.skip('should stay at 1900 when the down button is clicked at 1900', () => {
            // TODO: Implement in future patch release
            setInputValue('#year', '1900');
            clickButton('#year-down');
            
            const year = parseInt(document.querySelector('#year').value);
            expect(year).toBe(1900);
        });

        it.skip('should stay at 2100 when the up button is clicked at 2100', () => {
            // TODO: Implement in future patch release
            setInputValue('#year', '2100');
            clickButton('#year-up');
            
            const year = parseInt(document.querySelector('#year').value);
            expect(year).toBe(2100);
        });
    });

    describe('Aggregation Execution', () => {
        it('should send the form values to the backend when Execute is pressed', async () => {
            const calls = [];
            window.__TAURI__.core.invoke = async (cmd, args) => {
                calls.push({ cmd, args });
                return [];
            };
            
            setInputValue('#year', '2024');
            setInputValue('#month', '11');
            setInputValue('#group-by', 'category2');
            
            clickButton('#execute-btn');
            
            await waitFor(100);
            
            expect(calls.length).toBe(1);
            expect(calls[0].cmd).toBe('get_monthly_aggregation');
            expect(calls[0].args.year).toBe(2024);
            expect(calls[0].args.month).toBe(11);
            expect(calls[0].args.groupBy).toBe('category2');
        });

        it('should show the result rows when the aggregation returns data', async () => {
            window.__TAURI__.core.invoke = async () => [
                { group_key: 'EXPENSE', group_name: 'Expense', total_amount: -50000, count: 10, avg_amount: -5000 },
                { group_key: 'INCOME', group_name: 'Income', total_amount: 100000, count: 2, avg_amount: 50000 }
            ];
            
            setInputValue('#year', '2024');
            setInputValue('#month', '11');
            setInputValue('#group-by', 'category1');
            
            clickButton('#execute-btn');
            
            await waitFor(200);
            
            const resultsTable = document.querySelector('#results-table');
            expect(resultsTable).toBeTruthy();
            
            const tableData = getTableData('#results-table');
            expect(tableData.length).toBe(2);
            expect(tableData[0][0]).toBe('Expense'); // First column of first row
            expect(tableData[1][0]).toBe('Income'); // First column of second row
        });

        it('should show the number of result rows when the aggregation returns data', async () => {
            window.__TAURI__.core.invoke = async () => [
                { group_key: 'CAT1', group_name: 'Category 1', total_amount: -10000, count: 5, avg_amount: -2000 },
                { group_key: 'CAT2', group_name: 'Category 2', total_amount: -20000, count: 10, avg_amount: -2000 }
            ];
            
            clickButton('#execute-btn');
            
            await waitFor(200);
            
            const resultCount = document.querySelector('#result-count');
            expect(resultCount).toBeTruthy();
            expect(resultCount.textContent).toMatch(/2/);
        });

        it('should show an empty table when the aggregation returns no rows', async () => {
            window.__TAURI__.core.invoke = async () => [];
            
            clickButton('#execute-btn');
            
            await waitFor(200);
            
            const resultsTable = document.querySelector('#results-table');
            const tbody = resultsTable?.querySelector('tbody');
            expect(tbody?.children.length).toBe(0);
        });

        it('should show the loading indicator when the aggregation is running and hide it when it ends', async () => {
            window.__TAURI__.core.invoke = async () => {
                await new Promise(resolve => setTimeout(resolve, 50));
                return [];
            };
            
            clickButton('#execute-btn');
            
            // Check immediately - loading should be visible
            expect(isVisible('#loading-indicator')).toBe(true);
            
            await waitFor(100);
            
            // Should be hidden after completion
            expect(isVisible('#loading-indicator')).toBe(false);
        });

        it('should show an error when the backend fails', async () => {
            window.__TAURI__.core.invoke = async () => {
                throw new Error('Database connection failed');
            };
            
            clickButton('#execute-btn');
            
            await waitFor(200);
            
            const errorMessage = document.querySelector('.message.error');
            expect(errorMessage).toBeTruthy();
            expect(errorMessage.textContent).toContain('Database connection failed');
        });

        it('should format the amount with thousands separators when the result is shown', async () => {
            window.__TAURI__.core.invoke = async () => [
                { group_key: 'TEST', group_name: 'Test', total_amount: -123456, count: 1, avg_amount: -123456 }
            ];
            
            clickButton('#execute-btn');
            
            await waitFor(200);
            
            const tableData = getTableData('#results-table');
            expect(tableData.length).toBeGreaterThan(0);
            expect(tableData[0][1]).toContain('-123,456'); // Second column is amount
        });
    });

    describe('Account Note Display', () => {
        it('should show note when account grouping is selected', async () => {
            setInputValue('#group-by', 'account');
            clickButton('#execute-btn');
            
            await waitFor(200);
            
            const accountNote = document.querySelector('#account-note');
            expect(isVisible('#account-note')).toBe(true);
        });

        it('should hide note when category grouping is selected', async () => {
            setInputValue('#group-by', 'category1');
            clickButton('#execute-btn');
            
            await waitFor(200);
            
            expect(isVisible('#account-note')).toBe(false);
        });

        it('should hide note when shop grouping is selected', async () => {
            setInputValue('#group-by', 'shop');
            clickButton('#execute-btn');
            
            await waitFor(200);
            
            expect(isVisible('#account-note')).toBe(false);
        });
    });

    describe('Filter Toggle', () => {
        it('should toggle filter section when header is clicked', () => {
            const filterForm = document.querySelector('#filter-form-content');
            const initialDisplay = window.getComputedStyle(filterForm).display;
            
            clickButton('#filter-header');
            
            const newDisplay = window.getComputedStyle(filterForm).display;
            expect(newDisplay).not.toBe(initialDisplay);
        });

        it('should toggle the filter section when the toggle button is clicked', () => {
            const filterForm = document.querySelector('#filter-form-content');
            const initialDisplay = window.getComputedStyle(filterForm).display;
            
            clickButton('#toggle-filter-btn');
            
            const newDisplay = window.getComputedStyle(filterForm).display;
            expect(newDisplay).not.toBe(initialDisplay);
        });
    });

    describe('Grouping Axis Changes', () => {
        it('should send groupBy category1 when category1 is selected', async () => {
            window.__TAURI__.core.invoke = async (cmd, args) => {
                expect(args.groupBy).toBe('category1');
                return [{ group_key: 'EXPENSE', group_name: 'Expense', total_amount: -50000, count: 10, avg_amount: -5000 }];
            };
            
            setInputValue('#group-by', 'category1');
            clickButton('#execute-btn');
            await waitFor(100);
        });

        it('should send groupBy category2 when category2 is selected', async () => {
            window.__TAURI__.core.invoke = async (cmd, args) => {
                expect(args.groupBy).toBe('category2');
                return [{ group_key: 'FOOD', group_name: 'Food', total_amount: -30000, count: 15, avg_amount: -2000 }];
            };
            
            setInputValue('#group-by', 'category2');
            clickButton('#execute-btn');
            await waitFor(100);
        });

        it('should send groupBy category3 when category3 is selected', async () => {
            window.__TAURI__.core.invoke = async (cmd, args) => {
                expect(args.groupBy).toBe('category3');
                return [{ group_key: 'DINING', group_name: 'Dining Out', total_amount: -15000, count: 5, avg_amount: -3000 }];
            };
            
            setInputValue('#group-by', 'category3');
            clickButton('#execute-btn');
            await waitFor(100);
        });

        it('should send groupBy account when account is selected', async () => {
            window.__TAURI__.core.invoke = async (cmd, args) => {
                expect(args.groupBy).toBe('account');
                return [{ group_key: 'CASH', group_name: 'Cash', total_amount: -25000, count: 20, avg_amount: -1250 }];
            };
            
            setInputValue('#group-by', 'account');
            clickButton('#execute-btn');
            await waitFor(100);
        });

        it('should send groupBy shop when shop is selected', async () => {
            window.__TAURI__.core.invoke = async (cmd, args) => {
                expect(args.groupBy).toBe('shop');
                return [{ group_key: '1', group_name: 'Convenience Store', total_amount: -10000, count: 8, avg_amount: -1250 }];
            };
            
            setInputValue('#group-by', 'shop');
            clickButton('#execute-btn');
            await waitFor(100);
        });
    });

    describe('Future Date Validation', () => {
        it('should show an error when the month is in the future', async () => {
            const now = new Date();
            const futureYear = now.getFullYear() + 1;
            
            setInputValue('#year', futureYear.toString());
            setInputValue('#month', '1');
            clickButton('#execute-btn');
            
            await waitFor(100);
            
            const errorMessage = document.querySelector('.message.error');
            expect(errorMessage).toBeTruthy();
            expect(errorMessage.textContent).toMatch(/future/i);
        });

        it('should show no error when the month is the current month', async () => {
            window.__TAURI__.core.invoke = async () => [];
            
            const now = new Date();
            setInputValue('#year', now.getFullYear().toString());
            setInputValue('#month', (now.getMonth() + 1).toString());
            clickButton('#execute-btn');
            
            await waitFor(100);
            
            const errorMessage = document.querySelector('.message.error');
            expect(errorMessage === null || !isVisible(".message.error")).toBe(true);
        });
    });
});
