# Setup Guide

**Last Updated**: 2026-12-31 JST

---

## Table of Contents

1. [Overview](#overview)
2. [Installation](#installation)
3. [First Settings](#first-settings)
4. [Where Your Data Is Stored](#where-your-data-is-stored)
5. [Troubleshooting](#troubleshooting)
6. [Next Steps](#next-steps)

---

## Overview

This guide covers what to do between installing KakeiBon by Rust and starting your budget.

---

## Installation

### Using a Prebuilt Package

Packages for Linux, Windows and macOS are on the [Releases page](https://github.com/BonoJovi/KakeiBonByRust/releases/latest). See the [Installation Guide](INSTALLATION_GUIDE.md) for the steps on each OS and what to do about the warning shown because the app is not signed.

### Building from Source

To build it yourself, follow "Build from Source" in the [Installation Guide](INSTALLATION_GUIDE.md). To take part in development, see the [Development Setup Guide](../../developer/en/setup/DEVELOPMENT_SETUP.md).

---

## First Settings

### Registering the Administrator and a General User

1. On the first start, register the **administrator** (user name up to 128 characters, password 16 characters or more)
2. On the login screen, log in as the administrator
3. On the next screen, register a **general user**
4. Log out of the administrator with **File** → **Logout**, and log in as the general user

You keep your budget as the general user. See [Initial Setup in the User Manual](USER_MANUAL_en.md#initial-setup).

### Language and Text Size

**Language** in the menu bar switches between 日本語 and English, and **Font Size** changes the text size.

### Aggregation Start Days

To move where months and years start, for example to your payday, use **Open Period Settings** in **Admin** → **Master Data** → **User Management**. See [Aggregation Period Settings in the User Manual](USER_MANUAL_en.md#aggregation-period-settings).

### Accounts and Categories

1. Add your accounts, such as your wallet and bank, in **Account Management**
2. Categories are set up from the start. In **Category Management**, add any you are missing and hide the ones you do not use

---

## Where Your Data Is Stored

Your data is in the `.kakeibon` folder in your home folder.

| File | Contents |
|------|----------|
| `KakeiBonCommon.sqlite3` | Login details and other data shared by all users |
| `users/<user ID>.sqlite3` | Each user's budget, encrypted |
| `KakeiBon.json` | Settings such as the language and font size |

- Linux / macOS: `~/.kakeibon`
- Windows: `C:\Users\<user name>\.kakeibon`

To back up, quit the app and copy this folder. See [Backing Up Your Data in the Quick Start Guide](QUICK_START_GUIDE.md#backing-up-your-data).

---

## Troubleshooting

### The Application Does Not Start

- **Windows / macOS**: The app is not signed, so the OS warns you the first time. Allow it as the [Installation Guide](INSTALLATION_GUIDE.md) describes
- **Linux**: Check that the AppImage is executable (`chmod +x`)

For other causes, see the [Troubleshooting Guide](TROUBLESHOOTING.md).

### Database Errors

- Check that the `.kakeibon` folder can be written to
- Check the free disk space
- If that does not help, go back to the `.kakeibon` folder you backed up

### If You Forgot Your Password

For a general user, the administrator can set a new password. If you forgot the administrator's password, see [Troubleshooting in the User Manual](USER_MANUAL_en.md#forgot-your-password).

---

## Next Steps

- [Quick Start Guide](QUICK_START_GUIDE.md) - up to your first transaction
- [User Manual](USER_MANUAL_en.md) - every feature explained
- [FAQ](FAQ.md) - common questions
- **GitHub Issues**: [Report a problem](https://github.com/BonoJovi/KakeiBonByRust/issues)
