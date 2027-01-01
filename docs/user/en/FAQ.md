# Frequently Asked Questions (FAQ)

**Last Updated**: 2026-12-31 JST

---

## Table of Contents
1. [Installation and Setup](#installation-and-setup)
2. [Login and Authentication](#login-and-authentication)
3. [Data Management](#data-management)
4. [Security](#security)
5. [Troubleshooting](#troubleshooting)
6. [Features](#features)
7. [Other](#other)

---

## Installation and Setup

### Q1. Which platforms does it run on?
**A**: Linux, Windows and macOS. Installers are on the [Releases page](https://github.com/BonoJovi/KakeiBonByRust/releases/latest). See the [Installation Guide](INSTALLATION_GUIDE.md) for the steps.

### Q2. What are the system requirements?
**A**: See [System Requirements in the Installation Guide](INSTALLATION_GUIDE.md#system-requirements). What you need to build from source is in the [Setup Guide](SETUP_GUIDE.md).

### Q3. Is the database created automatically?
**A**: Yes. On the first start, `KakeiBonCommon.sqlite3` is created in the `.kakeibon` folder in your home folder, and each user you register gets their own file in its `users` folder. You do not need to create them yourself.

---

## Login and Authentication

### Q4. What do I do on the first start?
**A**: Register in this order:
1. **Administrator**: Enter a user name (up to 128 characters) and a password (16 characters or more), and click **Register Administrator**
2. Log in as the administrator you registered
3. **General user**: On the next screen, register the user who keeps the budget day to day
4. Log out, and log in again as the general user

See [Initial Setup in the User Manual](USER_MANUAL_en.md#initial-setup) for details.

### Q5. What are the password requirements?
**A**: At least 16 characters. A long sentence you can remember is both safe and hard to forget.

### Q6. I forgot my password
**A**: For a general user, the administrator can set a new password. If you forgot the administrator's password, the database has to be created again, and every user's data becomes unavailable. See [Troubleshooting in the User Manual](USER_MANUAL_en.md#forgot-your-password) for the steps.

### Q7. Can I create more than one user?
**A**: Yes. The administrator can add general users in User Management. Each user's data is separate and cannot be seen by other users. There is only one administrator.

---

## Data Management

### Q8. Where is my data stored?
**A**: In the `.kakeibon` folder in your home folder (on Windows, `C:\Users\<user name>\.kakeibon`). Each user's budget is stored, encrypted, in `users/<user ID>.sqlite3`; login details and other shared data are in `KakeiBonCommon.sqlite3`.

Up to v2.10.0 everything was in one file, `KakeiBonDB.sqlite3`. After you update to v3.0.0, each user's data moves to their new file the first time they log in. Log in as the administrator first after updating. Once everyone has moved, `KakeiBonDB.sqlite3` is deleted. Moved data cannot be opened by older versions.

### Q9. How do I back up my data?
**A**: Quit the app, then copy the whole `.kakeibon` folder. `KakeiBonCommon.sqlite3` and the `users` folder only work together, so never back up just one of them.

When you run **Recalculate All Header Totals** on the dashboard, a backup of that user's file is also made automatically in the `users` folder before it runs (it stays encrypted).

### Q10. Can I move my data to another computer?
**A**: Yes. Put the `.kakeibon` folder you copied in Q9 in the home folder of the new computer. Log in with your original user name and password.

### Q11. Can I export my data?
**A**: Not at the moment. There is no export to CSV, PDF or other formats.

---

## Security

### Q12. Is my data safe?
**A**: Here is how it is handled:
- **Passwords**: Stored as Argon2id hashes. The password itself is never stored
- **Budget data**: The database file is not encrypted. Anyone who can use the same OS account on the PC can read it without the app. To protect your budget, give each person their own OS account
- **Stored locally**: Data stays on your own PC and is never sent anywhere

### Q13. Do I need an internet connection?
**A**: No. KakeiBon works offline.

### Q14. Is my data sent anywhere?
**A**: No. All data is stored on your own PC and never sent to an outside server.

---

## Troubleshooting

### Q15. The application does not start
**A**: Check that:
1. Your PC meets the [system requirements](INSTALLATION_GUIDE.md#system-requirements)
2. The `.kakeibon` folder in your home folder can be written to
3. There is enough free disk space

See the [Troubleshooting Guide](TROUBLESHOOTING.md) for more.

### Q16. I get a database error
**A**:
1. Check the free disk space and the read and write permissions of the `.kakeibon` folder
2. Quit the app and start it again
3. If that does not help, go back to the `.kakeibon` folder you backed up (Q9)

### Q17. I cannot log in
**A**:
- Check that the user name and password are correct (they are case-sensitive)
- Check that Caps Lock is off
- If you forgot your password, see Q6

### Q18. The screen does not look right
**A**:
- Restart the app
- Change the window size
- Change the text size with **Font Size** in the menu
- Update to the latest version

---

## Features

### Q19. How many categories can I register?
**A**: There is no limit. Categories have three levels: major (Expense / Income / Transfer, fixed), medium and minor. A new user starts with 20 medium and 126 minor categories.

### Q20. Can regular transactions be registered automatically?
**A**: Yes. **Recurring Rule** creates scheduled transactions in one go from a daily or monthly rule. See [Recurring Rules in the User Manual](USER_MANUAL_en.md#recurring-rules).

### Q21. Are there charts and statistics?
**A**: Yes.
- **Dashboard**: A pie chart of expenses by category, a bar chart comparing categories, a line chart of the monthly trend, and account balances
- **Aggregation screens**: Totals by category, account, shop and so on, for a day, week, month, year or any period

### Q22. Does it support more than one currency?
**A**: No. Japanese yen only.

### Q23. Is there a smartphone version?
**A**: No. Desktop only.

### Q24. Can it connect to my bank or credit card?
**A**: No. You enter transactions by hand.

---

## Other

### Q25. What is the license?
**A**: The MIT License. See [LICENSE](../../../LICENSE).

### Q26. What should I do if I find a bug?
**A**: Report it in GitHub Issues:
- https://github.com/BonoJovi/KakeiBonByRust/issues

### Q27. Where do I send feature requests?
**A**: Suggest them in GitHub Issues or Discussions.

### Q28. Are contributions welcome?
**A**: Yes, pull requests are welcome. See [CONTRIBUTING_en.md](../../../CONTRIBUTING_en.md).

### Q29. Where can I get support?
**A**:
- **Documentation**: [Documentation index](../../INDEX_en.md)
- **Issues**: GitHub Issues
- **Discussions**: GitHub Discussions

### Q30. Will I be told about updates?
**A**: The app has no automatic update notice. Watch the GitHub repository to be told about new releases.

---

## Related Documents

- [Installation Guide](INSTALLATION_GUIDE.md)
- [User Manual](USER_MANUAL_en.md)
- [Troubleshooting Guide](TROUBLESHOOTING.md)
- [Quick Start Guide](QUICK_START_GUIDE.md)

---

**If your question is not answered here, feel free to ask in GitHub Issues or Discussions.**
