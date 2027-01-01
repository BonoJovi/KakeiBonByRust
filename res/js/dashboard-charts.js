import { Chart } from 'chart.js';
import i18n from './i18n.js';
import { CHART_COLORS } from './consts.js';

// Chart instances
let charts = {
    expensePie: null,
    categoryBar: null,
    monthlyTrend: null
};

export function updateExpensePieChart(data, colorMap) {
    const canvas = document.getElementById('expense-pie-chart');
    const noDataEl = document.getElementById('expense-pie-no-data');

    // Filter expenses only (group_key starts with "EXPENSE/")
    const expenses = data.filter(d => d.group_key && d.group_key.startsWith('EXPENSE/'));

    if (expenses.length === 0) {
        if (charts.expensePie) {
            charts.expensePie.destroy();
            charts.expensePie = null;
        }
        canvas.style.display = 'none';
        noDataEl.classList.remove('hidden');
        return;
    }

    canvas.style.display = 'block';
    noDataEl.classList.add('hidden');

    // Destroy existing chart
    if (charts.expensePie) {
        charts.expensePie.destroy();
    }

    // Use color map for consistent colors
    const colors = expenses.map(d => colorMap[d.group_key] || CHART_COLORS[0]);

    charts.expensePie = new Chart(canvas, {
        type: 'pie',
        data: {
            labels: expenses.map(groupLabel),
            datasets: [{
                data: expenses.map(d => Math.abs(d.total_amount)),
                backgroundColor: colors,
                borderWidth: 1,
                borderColor: '#fff'
            }]
        },
        options: {
            responsive: true,
            maintainAspectRatio: false,
            plugins: {
                legend: {
                    position: 'right',
                    labels: {
                        boxWidth: 12,
                        padding: 10
                    }
                },
                tooltip: {
                    callbacks: {
                        label: function(context) {
                            const value = context.raw;
                            const total = context.dataset.data.reduce((a, b) => a + b, 0);
                            const percentage = ((value / total) * 100).toFixed(1);
                            return `${context.label}: ${formatAmount(value)} (${percentage}%)`;
                        }
                    }
                }
            }
        }
    });
}

// Details without a category2 form a group with an empty name; label it like
// the aggregation screens do (latent-scan2 A6).
function groupLabel(d) {
    return d.group_name || i18n.t('common.unspecified');
}

export function updateCategoryBarChart(data, colorMap) {
    const canvas = document.getElementById('category-bar-chart');
    const noDataEl = document.getElementById('category-bar-no-data');

    // The bar chart plots expenses only, so a month with income alone has
    // nothing to draw and shows the "no data" message (latent-scan2 A1).
    const expenses = data.filter(d => d.group_key && d.group_key.startsWith('EXPENSE/'));

    if (expenses.length === 0) {
        if (charts.categoryBar) {
            charts.categoryBar.destroy();
            charts.categoryBar = null;
        }
        canvas.style.display = 'none';
        noDataEl.classList.remove('hidden');
        return;
    }

    canvas.style.display = 'block';
    noDataEl.classList.add('hidden');

    // Destroy existing chart
    if (charts.categoryBar) {
        charts.categoryBar.destroy();
    }

    // Largest expense first. Expense totals are negative (signed by
    // category1), so sort by magnitude; sorting the signed values put the
    // smallest expenses first and dropped the largest from the top 10
    // (latent-scan2 A1).
    const sortedExpenses = [...expenses].sort(
        (a, b) => Math.abs(b.total_amount) - Math.abs(a.total_amount)
    );
    const top10Expenses = sortedExpenses.slice(0, 10);

    // Use color map for consistent colors with pie chart
    const colors = top10Expenses.map(d => colorMap[d.group_key] || CHART_COLORS[0]);

    charts.categoryBar = new Chart(canvas, {
        type: 'bar',
        data: {
            labels: top10Expenses.map(d => truncateLabel(groupLabel(d), 15)),
            datasets: [{
                label: i18n.t('dashboard.expense') || 'Expense',
                data: top10Expenses.map(d => Math.abs(d.total_amount)),
                backgroundColor: colors,
                borderColor: colors.map(c => darkenColor(c)),
                borderWidth: 1
            }]
        },
        options: {
            responsive: true,
            maintainAspectRatio: false,
            indexAxis: 'y',
            plugins: {
                legend: {
                    display: false
                },
                tooltip: {
                    callbacks: {
                        label: function(context) {
                            return formatAmount(context.raw);
                        }
                    }
                }
            },
            scales: {
                x: {
                    beginAtZero: true,
                    ticks: {
                        callback: function(value) {
                            return formatAmount(value);
                        }
                    }
                },
                y: {
                    ticks: {
                        autoSkip: false
                    }
                }
            }
        }
    });
}

export function updateMonthlyTrendChart(monthlyData) {
    const canvas = document.getElementById('monthly-trend-chart');
    const noDataEl = document.getElementById('monthly-trend-no-data');

    if (!monthlyData || monthlyData.length === 0) {
        if (charts.monthlyTrend) {
            charts.monthlyTrend.destroy();
            charts.monthlyTrend = null;
        }
        canvas.style.display = 'none';
        noDataEl.classList.remove('hidden');
        return;
    }

    canvas.style.display = 'block';
    noDataEl.classList.add('hidden');

    // Extract expense and income totals for each month
    const labels = monthlyData.map(m => m.label);
    const expenseData = monthlyData.map(m => {
        const expense = m.data.find(d => d.group_key === 'EXPENSE');
        return expense ? Math.abs(expense.total_amount) : 0;
    });
    const incomeData = monthlyData.map(m => {
        const income = m.data.find(d => d.group_key === 'INCOME');
        return income ? income.total_amount : 0;
    });
    const balanceData = monthlyData.map((m, i) => incomeData[i] - expenseData[i]);

    // Destroy existing chart
    if (charts.monthlyTrend) {
        charts.monthlyTrend.destroy();
    }

    charts.monthlyTrend = new Chart(canvas, {
        type: 'line',
        data: {
            labels: labels,
            datasets: [
                {
                    label: i18n.t('dashboard.expense') || 'Expense',
                    data: expenseData,
                    borderColor: '#e74c3c',
                    backgroundColor: 'rgba(231, 76, 60, 0.1)',
                    fill: false,
                    tension: 0.1
                },
                {
                    label: i18n.t('dashboard.income') || 'Income',
                    data: incomeData,
                    borderColor: '#27ae60',
                    backgroundColor: 'rgba(39, 174, 96, 0.1)',
                    fill: false,
                    tension: 0.1
                },
                {
                    label: i18n.t('dashboard.balance') || 'Balance',
                    data: balanceData,
                    borderColor: '#3498db',
                    backgroundColor: 'rgba(52, 152, 219, 0.1)',
                    fill: false,
                    tension: 0.1,
                    borderDash: [5, 5]
                }
            ]
        },
        options: {
            responsive: true,
            maintainAspectRatio: false,
            plugins: {
                legend: {
                    position: 'top'
                },
                tooltip: {
                    callbacks: {
                        label: function(context) {
                            return `${context.dataset.label}: ${formatAmount(context.raw)}`;
                        }
                    }
                }
            },
            scales: {
                y: {
                    beginAtZero: true,
                    ticks: {
                        callback: function(value) {
                            return formatAmount(value);
                        }
                    }
                }
            }
        }
    });
}

// Utility functions
export function updateChartTitles(monthPeriod, trendPeriod) {
    // Update pie chart title
    const pieTitle = document.querySelector('#expense-pie-card h3');
    if (pieTitle) {
        const baseTitle = i18n.t('dashboard.expense_by_category') || 'Expense by Category';
        pieTitle.textContent = `${baseTitle} (${monthPeriod})`;
    }

    // Update bar chart title
    const barTitle = document.querySelector('#category-bar-card h3');
    if (barTitle) {
        const baseTitle = i18n.t('dashboard.category_comparison') || 'Category Comparison';
        barTitle.textContent = `${baseTitle} (${monthPeriod})`;
    }

    // Update line chart title
    const lineTitle = document.querySelector('#monthly-trend-card h3');
    if (lineTitle) {
        const baseTitle = i18n.t('dashboard.monthly_trend') || 'Monthly Trend';
        lineTitle.textContent = `${baseTitle} (${trendPeriod})`;
    }
}

function generateColors(count) {
    return Array.from({length: count}, (_, i) => CHART_COLORS[i % CHART_COLORS.length]);
}

export function createCategoryColorMap(categories) {
    const colorMap = {};
    categories.forEach((item, index) => {
        colorMap[item.group_key] = CHART_COLORS[index % CHART_COLORS.length];
    });
    return colorMap;
}

function darkenColor(hex) {
    // Convert hex to RGB, darken by 20%, convert back to hex
    const r = parseInt(hex.slice(1, 3), 16);
    const g = parseInt(hex.slice(3, 5), 16);
    const b = parseInt(hex.slice(5, 7), 16);
    const factor = 0.8;
    const newR = Math.floor(r * factor);
    const newG = Math.floor(g * factor);
    const newB = Math.floor(b * factor);
    return `#${newR.toString(16).padStart(2, '0')}${newG.toString(16).padStart(2, '0')}${newB.toString(16).padStart(2, '0')}`;
}

// Sign before the currency symbol ("-¥30,000"), as on the aggregation
// screens (latent-audit L12). The expense charts pass absolute values, but
// the trend chart's Balance series and the account balances can be negative
// (latent-scan2 A2). Axis ticks use the same full form rather than K / M
// abbreviations, which read poorly aloud and are unclear to many users.
export function formatAmount(amount) {
    const formatted = '¥' + Math.abs(amount).toLocaleString('ja-JP');
    return amount < 0 ? `-${formatted}` : formatted;
}

function truncateLabel(label, maxLength) {
    if (label.length <= maxLength) return label;
    return label.substring(0, maxLength - 2) + '...';
}
