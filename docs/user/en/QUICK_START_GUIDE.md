# Quick Start Guide

**Last Updated**: 2026-12-31 JST

---

## Before You Start

Make sure KakeiBon by Rust is installed. If it is not, see the [Installation Guide](INSTALLATION_GUIDE.md).

---

## Five-Minute Quick Start

### Step 1: Start KakeiBon by Rust

Start the installed app as you would any other app (from the Start menu on Windows, the Applications folder on macOS, or the app list or the AppImage on Linux).

### Step 2: Register the Administrator and a General User

On the first start, go through these steps:

1. **Register the administrator**: Enter a user name (up to 128 characters) and a password (16 characters or more), and click **Register Administrator**
2. **Log in as the administrator**: On the login screen that appears, log in as that administrator
3. **Register a general user**: On the next screen, register the user who keeps the budget day to day
4. **Log in as the general user**: Log out of the administrator with **File** → **Logout**, and log in as the general user

The administrator only manages users. You keep your budget as a general user.

### Step 3: Check the Categories

A general user starts with common categories already set up (20 medium and 126 minor categories).

1. Open **Admin** → **Master Data** → **Category Management**
2. Look at the three category levels
   - **Major**: Expense, Income, Transfer (fixed)
   - **Medium**: Food, transport and so on
   - **Minor**: Eating out, train and so on

Add any category you are missing, and hide the ones you do not use.

### Step 4: Add an Account

An account is where your money is (wallet, bank, credit card and so on).

1. Open **Admin** → **Master Data** → **Account Management**
2. Click **Add New Account**
3. Enter:
   - **Account code**: A short code for the account (for example `WALLET`)
   - **Account name**: For example Wallet or XYZ Bank
   - **Template**: Cash, Bank, Credit Card and so on
   - **Initial balance**: The balance when you start recording
4. Click **Save**

**Tip**: Add at least one account before you record transactions.

### Step 5: Record Your First Transaction

1. Open **Admin** → **Transaction Management**
2. Click **Add New Transaction**
3. Enter:
   - **Transaction date and time**
   - **Category (major)**: Expense, Income or Transfer
   - **From account** or **To account**: The account used
   - **Total amount**
   - **Memo**: Optional
4. Click **Save**

You have recorded your first transaction.

---

## What's Next

### Add Details

When one purchase mixes food and household goods, use **Manage Details** on the transaction's edit screen to break it down by medium and minor category. See the [User Manual](USER_MANUAL_en.md#adding-transaction-details).

### Register Monthly Transactions as Scheduled

For rent, salary and other transactions that come every month, **Recurring Rule** registers them in one go. See the [User Manual](USER_MANUAL_en.md#recurring-rules).

### View Aggregations

1. From **Admin** → **Reports**, open Daily, Weekly, Monthly, Yearly or Period Aggregation
2. Choose the period and **Group By** (category, account, shop and so on)
3. Click **Execute**

See the [Aggregation User Guide](AGGREGATION_USER_GUIDE.md).

### See Charts on the Dashboard

**Admin** → **Reports** → **Dashboard** shows a pie chart of expenses by category, a bar chart comparing categories, a line chart of the monthly trend, and account balances.

### Register Shops (Optional)

Register the shops you often use in **Shop Management**, and you can attach a shop to transactions and see totals by shop.

---

## Tips for Effective Use

### Daily Habits
- **Record right away**: Do not wait until the end of the day
- **Write clear memos**: They help when you look back later
- **Check account balances now and then**: Compare the dashboard's account balances with the real ones

### Monthly Review
- **Run the monthly aggregation**: See where the money went
- **Compare with the previous month**: Find the categories that grew
- **Review your categories**: Add or rename as needed

### Using It Safely
- **Use a long password** (16 characters or more)
- **Keep the administrator's recovery code**: it is shown once, when you register the administrator (or, after updating from v2.10.0 or earlier, when the administrator first logs in). If you forget the administrator's password, reset it with this code from the login screen
- **Back up regularly** (next section)

### Backing Up Your Data

Your data is in the `.kakeibon` folder.

- Login details and other shared data: `KakeiBonCommon.sqlite3`
- Budget data (encrypted per user): the `users` folder
- Settings file: `KakeiBon.json`

The folder is `~/.kakeibon` on Linux / macOS and `%USERPROFILE%\.kakeibon` on Windows.

`KakeiBonCommon.sqlite3` and the `users` folder only work together. Quit the app and copy the whole folder.

```bash
# Linux / macOS
tar -czf ~/backups/kakeibon_backup_$(date +%Y%m%d).tar.gz -C ~ .kakeibon

# Windows (PowerShell)
Compress-Archive -Path "$env:USERPROFILE\.kakeibon" -DestinationPath "$env:USERPROFILE\backups\kakeibon_backup_$(Get-Date -Format 'yyyyMMdd').zip"
```

To restore, quit the app and replace the `.kakeibon` folder with the backup.

```bash
# Linux / macOS
tar -xzf ~/backups/kakeibon_backup_20261231.tar.gz -C ~

# Windows (PowerShell)
Expand-Archive -Path "$env:USERPROFILE\backups\kakeibon_backup_20261231.zip" -DestinationPath "$env:USERPROFILE" -Force
```

The settings file (`KakeiBon.json`) holds settings such as the language and font size.

---

## Common Questions

### Q: Can I change the language?
**A:** Yes. Switch between 日本語 and English from **Language** in the menu.

### Q: I forgot my password. What do I do?
**A:** For a general user, the administrator can set a new password. If you forgot the administrator's password, see [Troubleshooting in the User Manual](USER_MANUAL_en.md#forgot-your-password).

### Q: Can several people use KakeiBon by Rust at the same time?
**A:** It is made for one person at a time on one PC. Separate users keep their data separate, but they cannot use it at the same time.

### Q: Can I import data from other apps?
**A:** There is no import feature. You enter transactions by hand.

### Q: My transaction list is getting long. How do I filter it?
**A:** Use the filters in Transaction Management to narrow it by period, category, amount or a keyword in the memo.

---

## Getting Help

### Documentation
- [User Manual](USER_MANUAL_en.md) - every feature explained
- [Installation Guide](INSTALLATION_GUIDE.md) - how to install
- [Troubleshooting Guide](TROUBLESHOOTING.md) - common problems
- [Aggregation User Guide](AGGREGATION_USER_GUIDE.md) - aggregation in detail

### Support
- **GitHub Issues**: [Bug reports and feature requests](https://github.com/BonoJovi/KakeiBonByRust/issues)
- **Discussions**: [Questions and ideas](https://github.com/BonoJovi/KakeiBonByRust/discussions)

---

## You're All Set

You now know the basics of KakeiBon by Rust. Start recording your transactions and see your budget take shape.
