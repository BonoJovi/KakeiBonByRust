# KakeiBon by Rust User Manual

**Last Updated**: 2026-12-31 JST

---

## Table of Contents

1. [Introduction](#introduction)
2. [Initial Setup](#initial-setup)
3. [Basic Operations](#basic-operations)
4. [User Management](#user-management)
5. [Category Management](#category-management)
6. [Account Management](#account-management)
7. [Shop Management](#shop-management)
8. [Manufacturer and Product Management](#manufacturer-and-product-management)
9. [Transaction Management](#transaction-management)
10. [Recurring Rules](#recurring-rules)
11. [Aggregation](#aggregation)
12. [Dashboard](#dashboard)
13. [Settings](#settings)
14. [Troubleshooting](#troubleshooting)

---

## Introduction

KakeiBon by Rust is a desktop app for recording and reviewing your household budget. All data stays on your own PC and is never sent over the internet.

### Key Features

- **Transactions**: Record income, expenses and transfers, with details, scheduled transactions and cancellations
- **Recurring rules**: Register rent, salary and other regular transactions as scheduled transactions in one go
- **Categories**: Classify transactions with three category levels
- **Accounts**: Cash, bank, card and other accounts with their balances
- **Shops, manufacturers and products**: Register the shops and products you use often
- **Aggregation and dashboard**: Totals and charts by day, week, month, year or any period
- **Japanese and English**: Switch the screen language at any time
- **Font size**: Make the text easier to read

### System Requirements

- **OS**: Linux, Windows, macOS (see the [Installation Guide](INSTALLATION_GUIDE.md#system-requirements) for details)
- See the [Installation Guide](INSTALLATION_GUIDE.md) for how to install

---

## Initial Setup

### 1. Starting the Application

Start the installed app. On the first start, the folder for your data (`.kakeibon` in your home folder) is created automatically.

### 2. Creating the Administrator Account

On the first start, the **Initial Setup - Register Administrator** screen appears.

1. Enter a **User name** (up to 128 characters, with no spaces at the start or end)
2. Enter a **Password** (16 characters or more), and the same again in the confirmation field
3. Click **Register Administrator**

### 3. Logging In as the Administrator

When registration finishes, the login screen appears. Log in with the administrator's user name and password you just registered.

### 4. Registering a General User

The **Register General User Account** screen follows. The administrator only manages users; you keep your budget as a general user.

1. Enter a user name and password
2. Click **Register User**

A general user starts with a default set of categories (20 medium and 126 minor categories).

### 5. Logging In Again as the General User

Log out of the administrator with **File** → **Logout**, and log in as the general user you registered. From here you can start keeping your budget.

---

## Basic Operations

### Menu Bar

Open each feature from the menu bar at the top of the screen.

- **File**
  - Back to Main / Logout / Quit (`Ctrl+Q` also quits)
- **Admin**
  - Master Data: User Management, Category Management, Account Management, Shop Management, Manufacturer Management, Product Management
  - Transaction Management
  - Recurring Rule
  - Reports: Dashboard, Daily, Weekly, Monthly, Yearly and Period Aggregation
- **Language**: Switch between Japanese and English
- **Font Size**: Change the text size

On the Transaction Detail Management screen, **File** also has **Back to Transactions**.

### Changing the Font Size

1. Click **Font Size** in the menu bar
2. Choose a preset (Small, Medium, Large), or choose **Custom** and enter a percentage (50 to 200%)
3. Click **Apply**

The setting applies to every screen and is kept for the next start.

### Switching the Language

1. Click **Language** in the menu bar
2. Choose 日本語 or English

The screen switches language at once, and any list on screen is shown again in that language.

---

## User Management

### User Roles

- **Administrator**: Can add, edit and delete users. There is only one administrator
- **General user**: Records their own budget. Each user's data is separate and cannot be seen by other users

### Adding a General User

Only the administrator can do this.

1. Choose **Admin** → **Master Data** → **User Management**
2. Click **Add User**
3. Enter a user name and a password (16 characters or more)
4. Click **Save**

The new user starts with the default categories.

### Editing a User

1. In the user list, click **Edit** for the user
2. Change the user name
3. When you edit your own user, enter your **Current Password** (needed even when you only change the name; not needed when the administrator edits another user)
4. Click **Save**

### Changing a Password

To change your own password:

1. In the user list, click **Edit** for yourself
2. Enter your **Current Password**
3. Enter the new password (16 characters or more), and the same again in the confirmation field
4. Click **Save**

### Setting a New Password for a General User Who Forgot Theirs (Administrator)

When a general user forgets their password, the administrator can set a new one. The user's current password is not needed.

1. Log in as the administrator, and in the user list click **Edit** for that user
2. Enter the new password (16 characters or more), and the same again in the confirmation field
3. Click **Save**
4. Give the password to the user, and ask them to change it themselves after they log in

If you save with the password fields empty, the password does not change (only a change of user name is saved).

**Note**: This cannot be done for a user who has encrypted data. Encrypted data can only be read with the original password, so a new password would make it unreadable.

**This assumes you can trust the administrator**: An administrator who sets a new password can log in as that user with it and see or change their budget. Ask the user to change their password as soon as they log in. Once they have, the administrator can no longer log in as that user.

Also, the database file (`KakeiBonDB.sqlite3` in the `.kakeibon` folder) is not encrypted. Anyone who can use the same OS account on the PC can read it without the app. To protect your budget, give each person their own OS account.

### Deleting a User

1. In the user list, click **Delete** for the user
2. Click **Delete** in the confirmation window

**Note**: Deleting a user also deletes all of their transactions, categories, accounts and other data, and this cannot be undone. The administrator and the last general user cannot be deleted.

---

## Category Management

### Category Structure

Categories have three levels.

1. **Major category**: Expense / Income / Transfer. Fixed and cannot be changed
2. **Medium category**: Food, transport and so on. You can add, rename, reorder and hide them
3. **Minor category**: Eating out, train and so on. You can add, rename, reorder and hide them

### Adding a Medium Category

1. Choose **Admin** → **Master Data** → **Category Management**
2. Click the add button of a major category (Expense / Income / Transfer)
3. Enter the Japanese and English names (up to 128 characters each)
4. Click **Save**

Within one major category, two medium categories cannot share a name (in either language).

### Adding a Minor Category

1. Click the add button of a medium category
2. Enter the Japanese and English names
3. Click **Save**

### Editing a Category

1. Click **Edit** for a medium or minor category
2. Change the names
3. Click **Save**

### Reordering Categories

**↑** and **↓** swap the category with its visible neighbour. The change is saved at once.

### Hiding and Showing Categories

You can hide medium and minor categories you no longer use.

1. Click **Hide** for a medium or minor category
2. Click **Hide** in the confirmation window

A hidden category:

- No longer appears in the lists when you enter a transaction
- Stays in past transactions and in the totals
- Can still be chosen in the transaction list filter, with "(Disabled)" after its name
- Is marked as hidden in Category Management, and **Show** brings it back

**Minor categories when you hide or show a medium category**:

- Hiding a medium category also hides all of its minor categories
- Showing a medium category shows all of its minor categories again, including any you had hidden one by one before. Hide those again if needed

**Note**: Categories cannot be deleted, so that past transactions keep their category.

---

## Account Management

### Adding an Account

1. Choose **Admin** → **Master Data** → **Account Management**
2. Click **Add New Account**
3. Enter:
   - **Account code**: A short code for the account (up to 50 characters; letters are stored in upper case)
   - **Account name**: For example Wallet or XYZ Bank
   - **Template**: The kind of account (Cash, Bank, Credit Card, E-Money, Other)
   - **Initial balance**: The balance when you start recording
4. Click **Save**

### Using Account Templates

The template is the kind of account. Choose one of these five:

- Cash
- Bank
- Credit Card
- E-Money
- Other

A special account, Unspecified, exists from the start and cannot be changed or deleted.

### Editing an Account

1. In the account list, click **Edit** for the account
2. Change the name, template, initial balance or hidden setting (the account code cannot be changed)
3. Click **Save**

### Deleting an Account

1. In the account list, click **Delete** for the account
2. Click **Delete** in the confirmation window

**Note**: An account used by transactions or recurring rules cannot be deleted. Hide an account you no longer use instead.

---

## Shop Management

### Adding a Shop

1. Choose **Admin** → **Master Data** → **Shop Management**
2. Click **Add New Shop**
3. Enter the shop name (up to 128 characters) and, if you like, a memo
4. Click **Save**

Two shops cannot have the same name.

### Showing Hidden Items

Tick **Show Disabled Items** to include hidden shops in the list.

### Editing a Shop

1. In the shop list, click **Edit** for the shop
2. Change the name, memo or hidden setting
3. Click **Save**

### Deleting a Shop

1. In the shop list, click **Delete** for the shop
2. Click **Delete** in the confirmation window

A shop used by transactions or recurring rules cannot be deleted. Hide a shop you no longer use instead.

---

## Manufacturer and Product Management

### Adding a Manufacturer

1. Choose **Admin** → **Master Data** → **Manufacturer Management**
2. Click **Add Manufacturer**
3. Enter the manufacturer name and, if you like, a memo
4. Click **Save**

A manufacturer used by products cannot be deleted.

### Adding a Product

1. Choose **Admin** → **Master Data** → **Product Management**
2. Click **Add Product**
3. Enter the product name, the manufacturer (optional) and, if you like, a memo
4. Click **Save**

Registered products are offered as suggestions when you enter an item name in a detail. A product used by details cannot be deleted.

### Showing Hidden Products

As in Shop Management, use **Show Disabled Items**.

---

## Transaction Management

A transaction has overall information (the header) and, optionally, a breakdown (the details).

### Adding a Transaction Header

1. Choose **Admin** → **Transaction Management**
2. Click **Add New Transaction**
3. Enter:
   - **Transaction date and time**
   - **Category (major)**: Expense / Income / Transfer
   - **From account**: Needed for expenses and transfers
   - **To account**: Needed for income and transfers
   - **Shop**: Optional
   - **Total amount**
   - **Tax Rounding**: Round Down / Round Half / Round Up
   - **Tax Type**: Tax Included (the amount contains the tax) / Tax Excluded (the tax is added on top)
   - **Memo**: Optional
   - **Scheduled Transaction**: Tick for a transaction that has not happened yet
4. Click **Save**

### Adding Transaction Details

1. On the transaction's edit screen, click **Manage Details** (header changes are saved before you move)
2. Click **+ Add Detail**
3. Enter:
   - **Medium** and **minor category**: Optional
   - **Item Name**: Registered products are suggested as you type. Choosing one links the detail to that product
   - **Tax Rate (%)**: 0 / 8 / 10
   - **Amount (Excl. Tax)** or **Amount (Incl. Tax)**: Enter either, and the other and the tax are calculated
   - **Memo**: Optional
4. Click **Save**

### Automatic Tax Calculation

- Enter the amount excluding tax, and the amount including tax and the tax are calculated
- Enter the amount including tax, and the amount excluding tax and the tax are calculated
- Fractions are handled by the header's **Tax Rounding**

When the details do not add up to the header's total, a message asks whether to make the totals match.

### Scheduled Transactions

A transaction with **Scheduled Transaction** ticked is marked "Scheduled" in the list.

- The list shows it only when **Include Scheduled** is ticked
- Aggregation counts it only when **Include Scheduled** is ticked. Account balances never include it
- When it actually happens, click **Confirm** in the list to make it actual

### Filtering

The transaction list can be filtered by:

- **Period**: start date to end date
- **Category**: major → medium → minor
- **Amount Range**: minimum to maximum
- **Keyword**: search in the memo
- **Include Scheduled**

### Editing a Transaction

1. In the transaction list, click **Edit** for the transaction
2. Change it
3. Click **Save**

The major category of a transaction that has details cannot be changed.

### Deleting a Transaction

1. In the transaction list, click **Delete** for the transaction
2. Click **Delete** in the confirmation window

**Note**: Deleting a header also deletes all of its details. This cannot be undone.

### Cancelling a Transaction

Use this when a purchase itself is cancelled and the money comes back to you. The cancelled expense and its refund are left out of the totals.

1. In the transaction list, click **Edit** for the cancelled expense
2. Click **Register Cancellation**
3. Enter the refund date and time, and click **Register**

The app creates the refund (income) for you, for the same amount as the expense, into the account you paid from. In the list, the expense is marked "Cancelled" and the refund "Refund".

- **Which expenses**: Actual (not scheduled) expenses that have a paying account
- **No partial refunds**: A cancellation always covers the whole transaction
- **Refund date**: Cannot be before the date of the expense
- **What cannot be changed**: A cancelled expense and its refund cannot have their amount, category, account or scheduled setting changed (the date and memo can be)
- **Undoing a cancellation**: Delete the refund, and the expense counts in the totals again
- **Deleting the expense**: Deleting a cancelled expense also deletes its refund

#### How It Shows in the Totals and Account Balances

The cancelled expense and the refund are left out of every total (the dashboard charts and the aggregation screens). They are left out of the count as well as the amount, so averages are not skewed.

Account balances keep both the expense and the refund. The money leaves and comes back to the same account, so together they come to 0.

When the expense and the refund fall in different months, the months in between show this:

| | Account balance | Monthly income and expense |
|---|---|---|
| Month of the expense | Goes down | No change |
| Month of the refund | Goes up | No change |
| Overall | 0 | 0 |

Month by month, the money really was out of your account until the refund, so the balance shows it. Overall, the two cancel out. Both views are correct.

---

## Recurring Rules

Register a regular transaction, such as rent or salary, as a rule, and the scheduled transactions for the whole period are created at once.

### Creating a Rule

1. Choose **Admin** → **Recurring Rule**
2. Set the **Cycle**
   - **Cycle kind**: Daily (every N days) or Monthly (every N months)
   - **Interval**: For example 2 with Monthly means every two months
   - Daily: the **Anchor date** (the first day)
   - Monthly: **Day of month** (the last day of the month in a month without that day), **End of month**, or **Nth weekday of month**
   - **Start date** and **End date**
   - **Holiday shift**: No shift / Previous business day (like a payday) / Next business day (like a direct debit)
3. Fill in the **Header template** (shop, major category, accounts, tax settings, memo) and the **Detail template** (medium and minor category, item name, amount, memo)
4. Click **Create rule**

A scheduled transaction is created for every date in the period. The period must be within the years that have public holiday data (from 5 years before to 10 years after this year).

### Deleting a Rule

In **Existing rules**, click **Delete** and choose one of:

- **Delete rule only**: The scheduled transactions it created stay
- **Delete rule + transactions**: Transactions that are still scheduled are deleted too

Either way, confirmed transactions stay.

---

## Aggregation

### Choosing an Aggregation

| Aggregation | Use |
|-------------|-----|
| **Daily** | Income and expense on one day |
| **Weekly** | The week that contains a given day |
| **Monthly** | One month |
| **Yearly** | One year |
| **Period** | Any period |

On every screen, choose what to **Group By** (major, medium or minor category, account, shop and so on) and click **Execute**. Tick **Include Scheduled** to count scheduled transactions too.

### Monthly Aggregation

1. Choose **Admin** → **Reports** → **Monthly Aggregation**
2. Choose the year, month and grouping
3. Click **Aggregate**

Where a month starts and ends follows the [aggregation period settings](#aggregation-period-settings).

### Daily Aggregation

1. Choose **Admin** → **Reports** → **Daily Aggregation**
2. Choose the date (today at first) and grouping
3. Click **Aggregate**

### Weekly Aggregation

1. Choose **Admin** → **Reports** → **Weekly Aggregation**
2. Choose the reference date (today at first), the week start (Sunday or Monday) and grouping
3. Click **Aggregate**

### Yearly Aggregation

1. Choose **Admin** → **Reports** → **Yearly Aggregation**
2. Choose the year and grouping
3. Click **Aggregate**

Where a year starts follows the yearly start month and day in the [aggregation period settings](#aggregation-period-settings).

### Period Aggregation

1. Choose **Admin** → **Reports** → **Period Aggregation**
2. Choose the start and end dates (the 1st of this month to today at first) and grouping
3. Click **Aggregate**

### Reading the Results

- **Group**: The category, account or shop name. Transactions with no account or shop show as "Unspecified"
- **Net Amount (Income - Expense)**: Income counted as plus and expenses as minus
- **Count**
- **Average Net Amount**: Net amount ÷ count

**Notes**:

- Transfers count only when grouping by account: minus for the from account and plus for the to account. In other groupings they are 0
- The net amount only adds up the transactions recorded in the period. It does not include accounts' initial balances, because an initial balance is what the account held when you started recording, not money that moved in the period. Account balances do include initial balances
- Cancelled expenses and their refunds are left out of both the amount and the count ([Cancelling a Transaction](#cancelling-a-transaction))

See the [Aggregation User Guide](AGGREGATION_USER_GUIDE.md) for more.

---

## Dashboard

The dashboard shows your income and expenses as charts. Open it with **Admin** → **Reports** → **Dashboard**.

### What It Shows

Choose the year, month and how many months of trend to show (3 / 6 / 12) in the filters at the top, then click **Execute**.

- **Account Balances**: Each account's balance at the end of the reference date, from confirmed transactions only
- **Expense by Category** (pie chart): Each expense category's share
- **Category Comparison** (bar chart): The amounts per category side by side
- **Monthly Trend** (line chart): Income, expense and their difference over time

### Data Maintenance

**Recalculate All Header Totals** recalculates every transaction's total amount from its details. Use it when totals and details have drifted apart.

- A backup of the database is made automatically before it runs
- **View change log** lists the transactions that changed
- **Roll Back to Pre-Recalc Backup** undoes only what the recalculation changed

---

## Settings

### Language and Font Size

Change them from **Language** and **Font Size** in the menu bar. These two settings are shared by all users on the PC.

### Aggregation Period Settings

You can move where monthly and yearly aggregation periods start, for example to your payday. Each user has their own settings.

1. Open **Admin** → **Master Data** → **User Management**
2. Click **Open Period Settings**
3. Set the following and click **Save**
   - **Monthly start day** (1-31): For example, 25 makes a month run from the 25th to the 24th of the next month
   - **If the monthly start day falls on a weekend or public holiday**: Use the calendar date as-is / Shift to the preceding weekday / Shift to the following weekday
   - **Yearly start month** (1-12) and **Yearly start day** (1-31): For example, April 1 makes a year run from April to March

In a month without the chosen day, the last day of that month is used.

---

## Troubleshooting

### Cannot Log In

- Check your user name and password (they are case-sensitive)
- Passwords are 16 characters or more

### Forgot Your Password

**General user**: Ask the administrator to set a new password ([Setting a New Password for a General User Who Forgot Theirs](#setting-a-new-password-for-a-general-user-who-forgot-theirs-administrator)).

**Administrator**: There is no way to reset the administrator's password in the app. The database has to be created again, and **every user's data (transactions, categories, accounts and so on) becomes unavailable**.

1. Quit the app
2. Open this folder:
   - Linux / macOS: `.kakeibon` in your home folder (for example `~/.kakeibon`)
   - Windows: `.kakeibon` in your user folder (for example `C:\Users\<user name>\.kakeibon`)
   - If the `HOME` environment variable is set (development tools sometimes set it), it is `.kakeibon` in the folder `HOME` points to, on any OS
3. Rename `KakeiBonDB.sqlite3` (for example to `KakeiBonDB.sqlite3.old`). If `KakeiBonDB.sqlite3-wal` / `KakeiBonDB.sqlite3-shm` are in the same place, rename them the same way
4. Start the app. The administrator registration screen appears, so create the administrator again

If you only rename the files instead of deleting them, you can go back to your old data if you remember the password later. To go back:

1. Quit the app
2. Move the newly created `KakeiBonDB.sqlite3` (and `-wal` / `-shm`, if any) to another folder, or rename them
3. Give the old files their original names again (`KakeiBonDB.sqlite3`, `KakeiBonDB.sqlite3-wal`, `KakeiBonDB.sqlite3-shm`)
4. Start the app

### Data Does Not Appear

- Check the filter conditions
- Scheduled transactions only appear when **Include Scheduled** is ticked
- Hidden shops and similar items appear when **Show Disabled Items** is ticked

### Aggregation Results Look Wrong

- Check the transaction's major category (Expense / Income / Transfer)
- Check the period and the [aggregation period settings](#aggregation-period-settings)
- Remember that grouping by account also counts transfers
- Cancelled expenses and their refunds are not counted ([Cancelling a Transaction](#cancelling-a-transaction))

### The Application Does Not Start

See the [Troubleshooting Guide](TROUBLESHOOTING.md).

---

## More Information

- **Installation Guide**: [INSTALLATION_GUIDE.md](INSTALLATION_GUIDE.md)
- **Quick Start**: [QUICK_START_GUIDE.md](QUICK_START_GUIDE.md)
- **Aggregation User Guide**: [AGGREGATION_USER_GUIDE.md](AGGREGATION_USER_GUIDE.md)
- **FAQ**: [FAQ.md](FAQ.md)
- **Troubleshooting**: [TROUBLESHOOTING.md](TROUBLESHOOTING.md)
