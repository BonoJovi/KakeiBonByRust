# Aggregation User Guide

**Last Updated**: 2026-12-31 JST

## Table of Contents

1. [Overview](#overview)
2. [Five Kinds of Aggregation](#five-kinds-of-aggregation)
3. [Common Features](#common-features)
4. [Using Each Screen](#using-each-screen)
5. [Reading the Results](#reading-the-results)
6. [FAQ](#faq)
7. [Related Documents](#related-documents)

---

## Overview

Aggregation adds up the transactions you recorded, for a period and grouped the way you choose, so you can see how much came in and went out.

### What You Can Do

- **Income and expense by period**: a day, week, month, year or any period
- **By category**: major, medium or minor category
- **By account**: money in and out of each account (transfers included)
- **By shop**: how much you spent where

To see charts, use the [Dashboard](USER_MANUAL_en.md#dashboard).

### Information in the Results

- **Group**: The category, account or shop name
- **Net Amount**: Income counted as plus and expenses as minus
- **Count**: The number of matching transactions
- **Average Net Amount**: Net amount ÷ count

---

## Five Kinds of Aggregation

| Aggregation | Use | What you choose |
|-------------|-----|-----------------|
| **Monthly** | One month | Year and month |
| **Daily** | One day | Date |
| **Weekly** | One week | Reference date and week start |
| **Yearly** | One year | Year |
| **Period** | Any period | Start and end dates |

### Which One to Use

- Income and expense for each month → **Monthly**
- Today → **Daily**
- This week → **Weekly**
- A whole year → **Yearly**
- A set period, such as a trip → **Period**

---

## Common Features

### Choosing the Grouping

**Group By** chooses what the totals are grouped by.

1. **Category 1 (major)**: Expense, Income, Transfer
2. **Category 2 (medium)**: Food, transport and so on
3. **Category 3 (minor)**: Eating out, train and so on
4. **Account**: Each account, such as cash or a bank
5. **Shop**: Each shop

Monthly aggregation can also group by **Date** (day by day).

### Include Scheduled

Tick **Include Scheduled** to count [scheduled transactions](USER_MANUAL_en.md#scheduled-transactions) too. Otherwise only actual transactions are counted.

### Opening and Closing the Filter Panel

Click the **Filter** heading, or ▲ / ▼ on the right, to open or close the conditions.

### Running It

1. Choose the period
2. Choose the grouping
3. Click **Execute**

Pressing Enter in a date or year field also runs it.

---

## Using Each Screen

### 1. Monthly Aggregation

**Screen**: **Admin** → **Reports** → **Monthly Aggregation**

#### Steps

1. **Year**: Change it with ◀ / ▶, or type it
2. **Month**: Choose 1 to 12
3. Choose the **grouping**
4. Click **Execute**

#### Where a Month Starts

The first day of a month follows the [aggregation period settings](USER_MANUAL_en.md#aggregation-period-settings), the 1st at first. If you set the monthly start day to 25, for example, "December" runs from December 25 to January 24.

#### Initial Values

- Year and month: this month
- Grouping: Category 1

---

### 2. Daily Aggregation

**Screen**: **Admin** → **Reports** → **Daily Aggregation**

#### Steps

1. **Date**: Pick it from the calendar, or type it
2. Choose the **grouping**
3. Click **Execute**

#### Initial Values

- Date: today
- Grouping: Category 1

---

### 3. Weekly Aggregation

**Screen**: **Admin** → **Reports** → **Weekly Aggregation**

#### Steps

1. **Reference Date**: Any day in the week
2. **Week Start**: Sunday or Monday
3. Choose the **grouping**
4. Click **Execute**

#### The Week's Range

- **Monday start**: Monday to Sunday of the week containing the reference date
- **Sunday start**: Sunday to Saturday of the week containing the reference date

Example, with Thursday, December 31, 2026 as the reference date:
- Monday start: Monday, December 28 to Sunday, January 3, 2027
- Sunday start: Sunday, December 27 to Saturday, January 2, 2027

The week actually used is shown on screen.

#### Initial Values

- Reference date: today
- Week start: Monday
- Grouping: Category 1

---

### 4. Yearly Aggregation

**Screen**: **Admin** → **Reports** → **Yearly Aggregation**

#### Steps

1. **Year**: Change it with ◀ / ▶, or type it
2. Choose the **grouping**
3. Click **Execute**

#### Where a Year Starts

The start of a year follows the yearly start month and day in the [aggregation period settings](USER_MANUAL_en.md#aggregation-period-settings), January 1 (the calendar year) at first.

If you set the yearly start month to 4 and day to 1, for example, "2026" runs from April 1, 2026 to March 31, 2027 (the same way a Japanese fiscal year is counted).

#### Initial Values

- Year: this year
- Grouping: Category 1

---

### 5. Period Aggregation

**Screen**: **Admin** → **Reports** → **Period Aggregation**

#### Steps

1. Choose the **start date**
2. Choose the **end date**
3. Choose the **grouping**
4. Click **Execute**

#### Input Rules

- The start date cannot be after the end date

#### Initial Values

- Start date: the 1st of this month
- End date: today
- Grouping: Category 1

#### Examples

- **The last week**: 7 days ago to today
- **A quarter (3 months)**: October 1 to December 31
- **A trip**: November 1 to November 5

---

## Reading the Results

### The Results Table

| Group | Net Amount | Count | Average Net Amount |
|-------|------------|-------|--------------------|
| Food | -50,000 | 30 | -1,667 |
| Salary | 300,000 | 1 | 300,000 |

Transactions with no account or shop are grouped as "Unspecified".

### Plus and Minus

- **Plus**: Income (money came in)
- **Minus**: Expense (money went out)
- **Net**: Income and expenses added together

The net amount does not include accounts' initial balances. An initial balance is what the account held when you started recording, not money that moved in the period.

### How Transfers Count

A transfer moves money from one of your accounts to another (such as withdrawing cash from the bank to your wallet).

#### Grouping by Category or Shop

Transfers count as 0. The money only changes place, so in total it neither grows nor shrinks.

#### Grouping by Account

Grouping by account counts transfers.

- **From account**: minus
- **To account**: plus

The screen notes at the bottom that account aggregation includes transfers.

### Cancelled Transactions

An expense with a [cancellation](USER_MANUAL_en.md#cancelling-a-transaction) registered, and its refund, are left out of both the amount and the count.

---

## FAQ

### Q1. No data appears

1. There are no transactions in the period → try another period
2. There are only scheduled transactions → tick **Include Scheduled**
3. The month or year boundaries are not what you expected → check the [aggregation period settings](USER_MANUAL_en.md#aggregation-period-settings)

### Q2. Almost every amount is negative

Expenses are shown as minus, so expense categories are negative. Looking at the largest negative categories first helps you improve your budget.

### Q3. Grouping by account gives different amounts

Only grouping by account counts transfers.

- By category or shop: transfers are 0
- By account: transfers count (you see money moving between accounts)

### Q4. The week's range is unclear

The week actually used is shown on the screen.

---

## Related Documents

- [User Manual](USER_MANUAL_en.md)
- [Aggregation API Reference](../../developer/en/api/API_AGGREGATION.md) - for developers
