# KakeiBon User Manual

**Version**: 1.0.1  
**Last Updated**: 2025-12-05 05:31 JST

---

## Table of Contents

1. [Introduction](#introduction)
2. [Initial Setup](#initial-setup)
3. [Basic Operations](#basic-operations)
4. [User Management](#user-management)
5. [Category Management](#category-management)
6. [Account Management](#account-management)
7. [Store Management](#store-management)
8. [Manufacturer & Product Management](#manufacturer--product-management)
9. [Transaction Management](#transaction-management)
10. [Aggregation Features](#aggregation-features)
11. [Settings](#settings)
12. [Troubleshooting](#troubleshooting)

---

## Introduction

KakeiBon is a desktop application designed to support personal finance management.

### Key Features

- **Transaction Management**: Record and manage income, expenses, and transfers
- **Category Management**: Classify expenses with 3-level hierarchical categories
- **Account Management**: Centrally manage multiple account balances
- **Store Management**: Register and manage frequently used stores
- **Product Management**: Record purchased products and manufacturers
- **Aggregation Features**: Daily, weekly, monthly, yearly, and custom period aggregation
- **Multilingual Support**: Japanese and English
- **Security**: Password encryption and data encryption

### System Requirements

- **OS**: Linux (Windows/macOS support planned)
- **Required Software**:
  - Rust 1.70 or higher
  - Node.js 20 or higher
  - SQLite 3.35 or higher
  - Various system libraries (see [Setup Guide](SETUP_GUIDE.md) for details)

---

## Initial Setup

### First Launch

1. **Launch the application**
   ```bash
   cargo tauri dev
   ```

2. **Admin Setup Screen**
   - Display language is automatically selected (Japanese/English)
   - Enter administrator information:
     - Username (4-20 characters, alphanumeric)
     - Password (minimum 16 characters)
     - Confirm password

3. **Click "Register" button**
   - User is created and initial setup is complete
   - The main screen is automatically displayed

### Login

- **Username**: Enter your registered username
- **Password**: Enter your password
- **Language Selection**: Select Japanese or English
- Click **"ログイン"/"Login"** button

---

## Basic Operations

### Main Screen Structure

```
┌─────────────────────────────────────────┐
│ Header: User Info | Language | Logout   │
├─────────────────────────────────────────┤
│ Menu (Left Side)                        │
│  - ユーザー管理 (User Management)        │
│  - 費目管理 (Category Management)        │
│  - 口座管理 (Account Management)         │
│  - 店舗管理 (Store Management)           │
│  - メーカー管理 (Manufacturer)           │
│  - 商品管理 (Product Management)         │
│  - 入出金管理 (Transaction Management)   │
│  - 集計 (Aggregation)                    │
│  - 設定 (Settings)                       │
├─────────────────────────────────────────┤
│ Content Area                             │
│  (Screen content displayed here)         │
└─────────────────────────────────────────┘
```

### Common Operations

#### Data Registration

1. Navigate to the target menu
2. Click **"新規登録"/"Add New"** button
3. Enter required information
4. Click **"登録"/"Register"** button

#### Data Editing

1. Select the data to edit from the list
2. Click **"編集"/"Edit"** button
3. Modify the information
4. Click **"更新"/"Update"** button

#### Data Deletion

1. Select the data to delete from the list
2. Click **"削除"/"Delete"** button
3. Confirm the deletion in the confirmation window
4. Click **"削除"/"Delete"** in the confirmation window

---

## User Management

**Available to**: Administrator only

### User Registration

1. Click menu **"ユーザー管理"/"User Management"**
2. Click **"新規ユーザー登録"/"Add New User"** button
3. Enter user information:
   - **Username**: 4-20 characters, alphanumeric
   - **Password**: Minimum 16 characters
   - **Confirm Password**: Re-enter password
   - **Role**: Administrator (0) or Regular User (1)
4. Click **"登録"/"Register"** button

### User Editing

1. Select user from the list
2. Click **"編集"/"Edit"** button
3. Modify information (password change is optional)
4. When you edit your own account, enter **"Current password"** (required even if you change only the username; not needed when an administrator edits another user)
5. Click **"Save"** button

### User Deletion

1. Select user from the list
2. Click **"削除"/"Delete"** button
3. Confirm deletion

**Note**: Cannot delete yourself

---

## Category Management

**Available to**: Administrator and Regular User

Manage the categories of income and expenses in a 3-level hierarchy.

### Category Structure

Categories have 3 levels:

1. **Major category (CATEGORY1)**: Expense (EXPENSE) / Income (INCOME) / Transfer (TRANSFER)
   - Fixed; cannot be changed
2. **Medium category (CATEGORY2)**: for example, food and transportation (20 by default)
   - Can be added, edited and reordered
3. **Minor category (CATEGORY3)**: for example, eating out and home cooking (126 by default)
   - Can be added, edited and reordered

Example:
```
Expense (major category)
  └─ Food (medium category)
      └─ Eating out (minor category)
```

### Adding a Medium Category

1. Select **"Admin"** → **"Master Data"** → **"Category Management"** from the menu
2. Click the **"Add Subcategory"** button of a major category (Expense / Income / Transfer)
3. Enter:
   - **Name (Japanese)**: the Japanese name of the medium category
   - **Name (English)**: the English name of the medium category
4. Click the **"Save"** button

### Adding a Minor Category

1. Click the **"Add Subcategory"** button of a medium category
2. Enter:
   - **Name (Japanese)**: the Japanese name of the minor category
   - **Name (English)**: the English name of the minor category
3. Click the **"Save"** button

### Editing a Category

1. Click the **"Edit"** button of a medium or minor category
2. Change the name
3. Click the **"Save"** button

### Reordering Categories

1. Click the **"↑"** or **"↓"** button of a category to move it
2. The change takes effect immediately

### Hiding and Showing Categories

A medium or minor category that is no longer used can be hidden.

1. Click the **"Hide"** button of the medium or minor category
2. Click **"Hide"** in the confirmation window

A hidden category:

- No longer appears in the selection lists when entering a transaction
- Stays in past transactions and in the aggregation
- Can still be selected in the transaction list filter, with **"(Disabled)"** after its name
- Is marked **"Hidden"** on the Category Management screen and comes back with the **"Show"** button

**Minor categories when a medium category is hidden or shown:**

- Hiding a medium category also hides all of its minor categories
- Showing the medium category again shows all of its minor categories again, including any that had been hidden one by one before the medium category was hidden. Hide those minor categories again if needed

**Note**: Categories cannot be deleted. This keeps them consistent with the transaction data.

---

## Account Management

**Available to**: Administrator and Regular User

Manage multiple financial accounts.

### Account Registration

1. Click menu **"口座管理"/"Account Management"**
2. Click **"新規口座登録"/"Add New Account"** button
3. Enter account information:
   - **Account Name**: Required
   - **Initial Balance**: Numeric value
   - **Description**: Optional
4. Click **"登録"/"Register"** button

### Account Balance

- Balance is automatically calculated based on transaction records
- View current balance in the account list

---

## Store Management

**Available to**: Administrator and Regular User

Manage frequently used stores for easier transaction entry.

### Store Registration

1. Click menu **"店舗管理"/"Store Management"**
2. Click **"新規店舗登録"/"Add New Store"** button
3. Enter store information:
   - **Store Name**: Required
   - **Description**: Optional
4. Click **"登録"/"Register"** button

---

## Manufacturer & Product Management

**Available to**: Administrator and Regular User

### Manufacturer Registration

1. Click menu **"メーカー管理"/"Manufacturer Management"**
2. Click **"新規メーカー登録"/"Add New Manufacturer"** button
3. Enter manufacturer name
4. Click **"登録"/"Register"** button

### Product Registration

1. Click menu **"商品管理"/"Product Management"**
2. Click **"新規商品登録"/"Add New Product"** button
3. Enter product information:
   - **Product Name**: Required
   - **Manufacturer**: Select from list
   - **Description**: Optional
4. Click **"登録"/"Register"** button

---

## Transaction Management

**Available to**: Administrator and Regular User

Record and manage income, expenses, and transfers.

### Transaction Types

- **Income**: Money received
- **Expense**: Money spent
- **Transfer**: Money moved between accounts

### Transaction Registration

1. Click menu **"入出金管理"/"Transaction Management"**
2. Click **"新規登録"/"Add New Transaction"** button
3. Select transaction type
4. Enter transaction information:
   - **Date**: Required
   - **Account**: Required
   - **Amount**: Required
   - **Category**: Required for expenses
   - **Store**: Optional
   - **Product**: Optional
   - **Memo**: Optional
5. Click **"登録"/"Register"** button

### Transaction List

- Displays registered transactions
- Can filter by date range, type, category, etc.
- Sort by date, amount, etc.

### Cancelling a Transaction

Use this when a purchase is cancelled and the money is paid back. The cancelled expense and its refund are left out of the totals.

1. In the transaction list, click **"Edit"** on the cancelled expense
2. Click **"Register Cancellation"**
3. Enter the refund date and click **"Register"**

The app creates the refund (an income) itself. It has the same amount as the expense and goes back into the account the expense was paid from. In the list, the expense is marked **"Cancelled"** and the refund **"Refund"**.

- **Which transactions**: an expense that is not scheduled and was paid from an account
- **No partial refunds**: a cancellation always covers the whole transaction
- **Refund date**: cannot be before the date of the expense
- **Locked fields**: a cancelled expense and its refund cannot change their amount, category, accounts or scheduled setting (the date and memo can be changed)
- **Undoing a cancellation**: delete the refund; the expense is counted in the totals again
- **Deleting the expense**: deleting a cancelled expense also deletes its refund

#### How it shows in the totals and the account balance

The cancelled expense and its refund are left out of every total (the dashboard charts and the aggregation screen). They leave the count as well as the amount, so averages stay right.

The account balance keeps both. The money goes out of and back into the same account, so together they add up to 0.

When the refund comes in a later month than the expense, each month looks like this:

| | Account balance | Monthly income − expenses |
|---|---|---|
| Month of the expense | Goes down | No change |
| Month of the refund | Goes up | No change |
| Overall | 0 | 0 |

Month by month, the money really was out of the account until the refund came, so the balance shows it. Overall, the two add up to 0. Both views are correct.

---

## Aggregation Features

**Available to**: Administrator and Regular User

Analyze income and expenses by period.

### Aggregation Types

1. **Daily**: Daily summary
2. **Weekly**: Weekly summary (Monday-Sunday)
3. **Monthly**: Monthly summary
4. **Yearly**: Yearly summary
5. **Custom Period**: Specify date range

### How to Aggregate

1. Click menu **"集計"/"Aggregation"**
2. Select aggregation type
3. Specify date range
4. Click **"集計"/"Aggregate"** button

### Aggregation Display

- Total income
- Total expenses
- Balance (Income - Expenses)
- Breakdown by category
- Graph display (if available)

**Note**:
- The totals cover only the transactions recorded in the period. An account's initial balance is not counted, because it is what the account held when you started recording, not money that moved in the period. The account balance does include it.
- A cancelled expense and its refund are left out of the totals, both their amounts and their count ([Cancelling a Transaction](#cancelling-a-transaction)).

---

## Settings

**Available to**: Administrator and Regular User

### Language Settings

- Switch between Japanese and English
- Available in header or settings screen

### Display Settings

- Color indicator mode (Low Vision Support)
- Theme settings (if available)

### Password Change

To change your own password:

1. In the user list, click **Edit** on your own row
2. Enter your current password
3. Enter the new password (minimum 16 characters) and the same password in the confirmation field
4. Click **Save**

### Setting a New Password for a User Who Forgot Theirs (Administrator)

When a regular user forgets their password, the administrator can set a new one. The user's current password is not needed.

1. Log in as the administrator and click **Edit** on that user's row in the user list
2. Enter the new password (minimum 16 characters) and the same password in the confirmation field
3. Click **Save**
4. Tell the user the new password and ask them to change it themselves after they log in

If the password fields are left blank, the password does not change (only a new user name is saved).

**Note**: A new password cannot be set this way for a user who has encrypted data. Encrypted data can only be read with the old password, so it would become unreadable.

**This assumes you can trust the administrator**: after setting a new password, the administrator can log in as that user with it and see or change their budget data. Ask the user to change the password themselves as soon as they log in. Once the user has changed it, the administrator can no longer log in as that user.

The database file (`KakeiBonDB.sqlite3` in the `.kakeibon` folder) is not encrypted. Anyone who can use the same OS account on the computer can read it without the application. To keep budget data private, give each person their own OS account.

---

## Troubleshooting

### Cannot Login

**Problem**: "Invalid username or password" error

**Solution**:
- Verify username and password are correct
- Check for typos
- If you forgot your password, see [Forgot Your Password](#forgot-your-password)

### Forgot Your Password

**Regular user**: Ask the administrator to set a new password for you (see [Setting a New Password for a User Who Forgot Theirs](#setting-a-new-password-for-a-user-who-forgot-theirs-administrator)).

**Administrator**: The application has no way to reset the administrator's password. The database has to be created again, and **all data of every user (transactions, categories, accounts and so on) can no longer be used**.

1. Quit the application
2. Open this folder:
   - Linux / macOS: `.kakeibon` in your home folder (for example `~/.kakeibon`)
   - Windows: `.kakeibon` in your user folder (for example `C:\Users\<user name>\.kakeibon`)
   - If the environment variable `HOME` is set (some development tools set it), the folder is `.kakeibon` in the folder `HOME` points to, on any OS
3. Rename `KakeiBonDB.sqlite3` (for example to `KakeiBonDB.sqlite3.old`). If `KakeiBonDB.sqlite3-wal` or `KakeiBonDB.sqlite3-shm` is in the same folder, rename them the same way
4. Start the application. The administrator setup screen appears; create the administrator again

Rename the files instead of deleting them, so the old data can be restored if you remember the password later. To restore it:

1. Quit the application
2. Move the newly created `KakeiBonDB.sqlite3` (and `-wal` / `-shm`, if present) to another folder, or rename them
3. Rename the old files back to their original names (`KakeiBonDB.sqlite3`, `KakeiBonDB.sqlite3-wal`, `KakeiBonDB.sqlite3-shm`)
4. Start the application

### Data Not Saving

**Problem**: Data disappears after registration

**Solution**:
- Check for validation errors
- Verify database file permissions
- Check application logs

### Application Crashes

**Problem**: Application freezes or crashes

**Solution**:
1. Restart the application
2. Check system logs:
   ```bash
   journalctl -xe
   ```
3. Verify system requirements
4. Report issue on GitHub

### Database Errors

**Problem**: "Database error" message

**Solution**:
- Verify SQLite is installed correctly
- Check database file permissions
- Backup and restore database if corrupted

---

## Support

### GitHub Repository

- **Repository**: https://github.com/BonoJovi/KakeiBonByRust
- **Issues**: https://github.com/BonoJovi/KakeiBonByRust/issues
- **Documentation**: https://github.com/BonoJovi/KakeiBonByRust/docs

### Reporting Issues

1. Check existing issues first
2. Create a new issue with:
   - Clear description of the problem
   - Steps to reproduce
   - Expected vs actual behavior
   - System information
   - Error messages/logs

### Contributing

See [CONTRIBUTING.md](../../../CONTRIBUTING.md) for contribution guidelines.

---

**Document Version**: 1.0.1  
**Last Updated**: 2025-12-05 05:31 JST
