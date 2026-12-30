# Translation Guide

**Version**: 1.0
**Last Updated**: 2026-12-31
**Target Audience**: Translators (No coding experience required)

---

## [List] Table of Contents

- [Overview](#overview)
- [Getting Started](#getting-started)
- [Translation System Architecture](#translation-system-architecture)
- [How to Add a New Language](#how-to-add-a-new-language)
- [Translation Workflow](#translation-workflow)
- [Translation Guidelines](#translation-guidelines)
- [Testing Your Translation](#testing-your-translation)
- [Submitting Your Translation](#submitting-your-translation)
- [FAQ](#faq)

---

## Overview

KakeiBon uses a database-driven internationalization (i18n) system. All user-facing text is stored in the `I18N_RESOURCES` table in the SQLite database.

### Current Status

- **Supported Languages**: Japanese (ja), English (en)
- **Translation Coverage**: 100% for ja and en

### Why Contribute?

Your translation helps make KakeiBon accessible to users worldwide. You don't need programming knowledge—just fluency in your target language!

---

## Getting Started

### Prerequisites

**No coding experience required!** You only need:

1. Fluency in your target language
2. Basic understanding of household finance terminology
3. A text editor (Notepad, TextEdit, or any editor)
4. Optional: Ability to build KakeiBon from source (for testing)

### Quick Start

1. **Check if your language is already supported**
   - Currently: Japanese (ja), English (en)
   - [See open translation requests](https://github.com/BonoJovi/KakeiBonByRust/issues?q=label%3Atranslation)

2. **Express your interest**
   - [Submit a translation request](https://github.com/BonoJovi/KakeiBonByRust/issues/new?template=translation.yml)
   - Indicate which language you want to translate

3. **Get the translation template**
   - We'll provide you with a CSV or spreadsheet template
   - Contains all English keys and values

4. **Translate and submit**
   - Fill in your translations
   - Submit via GitHub Issue or email

---

## Translation System Architecture

### How It Works

```
┌─────────────────────────────────────────────────────────────┐
│                    SQLite Database                          │
│                                                             │
│  ┌───────────────────────────────────────────────────────┐ │
│  │              I18N_RESOURCES Table                     │ │
│  ├──────────────┬──────────┬─────────────┬──────────────┤ │
│  │ RESOURCE_KEY │ LANG_CODE│   CATEGORY  │RESOURCE_VALUE│ │
│  ├──────────────┼──────────┼─────────────┼──────────────┤ │
│  │ app.title    │   en     │   general   │  KakeiBon    │ │
│  │ app.title    │   ja     │   general   │  家計簿      │ │
│  │ app.title    │   zh     │   general   │  记账本      │ │
│  └──────────────┴──────────┴─────────────┴──────────────┘ │
└─────────────────────────────────────────────────────────────┘
                            ↓
              ┌─────────────────────────────┐
              │   Rust Backend (Tauri)      │
              │   i18n Service              │
              └─────────────────────────────┘
                            ↓
              ┌─────────────────────────────┐
              │   JavaScript Frontend       │
              │   i18n.js                   │
              └─────────────────────────────┘
                            ↓
              ┌─────────────────────────────┐
              │   User Interface (HTML)     │
              │   <span data-i18n="key">    │
              └─────────────────────────────┘
```

### Database Schema

```sql
CREATE TABLE IF NOT EXISTS I18N_RESOURCES (
    RESOURCE_ID INTEGER NOT NULL,         -- unique across all languages
    RESOURCE_KEY VARCHAR(256) NOT NULL,   -- key (e.g. "common.save")
    LANG_CODE VARCHAR(10) NOT NULL,       -- language code (ja, en)
    RESOURCE_VALUE TEXT NOT NULL,         -- translated text
    CATEGORY VARCHAR(64),                 -- group
    DESCRIPTION VARCHAR(512),             -- description
    ENTRY_DT DATETIME NOT NULL,
    UPDATE_DT DATETIME,
    PRIMARY KEY(RESOURCE_ID),
    UNIQUE(RESOURCE_KEY, LANG_CODE)
);
```

The definition is in `res/sql/dbaccess.sql`.

### Translation Categories

| Category | Description | Example Keys |
|----------|-------------|--------------|
| `general` | General UI elements | `app.title`, `app.description` |
| `menu` | Menu items | `menu.file`, `menu.settings` |
| `button` | Button labels | `btn.save`, `btn.cancel` |
| `label` | Form labels | `label.username`, `label.password` |
| `msg` | Messages | `msg.save_success`, `msg.error` |
| `error` | Error messages | `error.invalid_input` |
| `validation` | Validation messages | `validation.required` |
| `placeholder` | Input placeholders | `placeholder.search` |

---

## How to Add a New Language

### Step 1: Language Code Selection

Use **ISO 639-1** language codes:

| Language | Code | Example |
|----------|------|---------|
| Chinese (Simplified) | `zh` | 记账本 |
| Korean | `ko` | 가계부 |
| French | `fr` | Livre de comptes |
| German | `de` | Haushaltsbuch |
| Spanish | `es` | Libro de cuentas |
| Portuguese | `pt` | Livro de contas |
| Italian | `it` | Libro dei conti |
| Russian | `ru` | Домашняя бухгалтерия |

### Step 2: Request Translation Template

1. Go to [Issues](https://github.com/BonoJovi/KakeiBonByRust/issues)
2. Click "New Issue" → "Translation Request"
3. Fill in:
   - **Target Language**: e.g., "Chinese (Simplified)"
   - **Language Code**: e.g., "zh"
   - **Your availability**: Can you translate? Review?

### Step 3: Receive Template

The maintainer will provide you with:

- **CSV file** or **Google Sheets** with:
  - Column A: `RESOURCE_KEY`
  - Column B: `CATEGORY`
  - Column C: `RESOURCE_VALUE (English)` (reference)
  - Column D: `RESOURCE_VALUE (Your Language)` (for you to fill)

Example CSV structure:

```csv
RESOURCE_KEY,CATEGORY,ENGLISH,YOUR_LANGUAGE
app.title,general,KakeiBon,
app.description,general,Household Budget Manager,
menu.file,menu,File,
menu.settings,menu,Settings,
btn.save,button,Save,
btn.cancel,button,Cancel,
```

---

## Translation Workflow

### 1. Review English Reference

Read through all English translations to understand:
- App functionality
- Context of each key
- Tone and formality level

### 2. Translate Keys

For each row:
1. **Understand the context**
   - What does this key represent?
   - Where is it used in the UI?
   - Is it a button, label, or message?

2. **Translate accurately**
   - Maintain the original meaning
   - Use natural phrasing in your language
   - Consider cultural appropriateness

3. **Maintain consistency**
   - Use the same terminology throughout
   - Keep the same tone and formality level

### 3. Handle Special Cases

#### Parameters in Strings

Some strings contain placeholders like `{0}`, `{1}`:

```
English: "Language changed to {0}."
Japanese: "言語を{0}に変更しました。"
Chinese: "语言已更改为{0}。"
```

**Important**: Keep the `{0}`, `{1}` placeholders in the same position where they make sense in your language.

#### HTML Tags

Some strings may contain HTML tags:

```
English: "Click <strong>Save</strong> to continue."
```

**Important**: Keep the HTML tags, translate only the text content.

#### Units and Numbers

Consider regional differences:
- Date formats (MM/DD/YYYY vs DD/MM/YYYY)
- Currency symbols (¥ vs $ vs €)
- Number separators (1,000.00 vs 1.000,00)

---

## Translation Guidelines

### 1. Accuracy

✅ **Good**: Accurate translation maintaining original meaning
```
English: "Delete this account?"
Chinese: "删除此账户？"
```

❌ **Bad**: Mistranslation or omission
```
English: "Delete this account?"
Chinese: "删除？" (Missing "this account")
```

### 2. Consistency

Maintain consistent terminology throughout:

| Term | Japanese | Chinese | Korean |
|------|----------|---------|--------|
| Account | 口座 | 账户 | 계좌 |
| Transaction | 入出金 | 交易 | 거래 |
| Category | 費目 | 类别 | 카테고리 |
| Budget | 予算 | 预算 | 예산 |

### 3. Natural Language

Use natural phrasing for your language:

✅ **Good**: Natural native expression
```
English: "Are you sure you want to delete?"
Japanese: "本当に削除しますか？"
```

❌ **Bad**: Word-for-word translation (sounds unnatural)
```
Japanese: "あなたは削除したいですか確実ですか？"
```

### 4. Formality Level

KakeiBon uses **polite but not overly formal** language:

- Not too casual (e.g., "Yo, save this?")
- Not too formal (e.g., "Would you be so kind as to save?")
- Professional and friendly

### 5. Cultural Appropriateness

Consider cultural context:
- Financial terms may vary by region
- Some concepts may not translate directly
- Use culturally appropriate examples

---

## Testing Your Translation

### Option 1: Visual Review

Review your translations in context:
1. Read through the CSV/spreadsheet
2. Imagine how each text appears in the UI
3. Check for consistency and naturalness

### Option 2: Test in the App (Recommended)

If you can build KakeiBon from source:

1. **Install dependencies** (see [Installation Guide](../../../user/en/INSTALLATION_GUIDE.md))

2. **Add your translations to the database**
   - The maintainer will help with this step
   - Or use the provided SQL script

3. **Build and run**
   ```bash
   cargo tauri build
   ./target/release/KakeiBon
   ```

4. **Switch to your language**
   - Settings → Language → Select your language

5. **Navigate through all screens**
   - Check every menu, button, and message
   - Look for:
     - Truncated text (too long)
     - Misaligned UI elements
     - Incorrect translations

6. **Report issues**
   - Take screenshots
   - Note which keys need adjustment

---

## Creating SQL INSERT Statements

Translations are added as INSERT statements in `res/sql/dbaccess.sql`. The app runs this file at every start and overwrites the texts, so new translations also reach existing databases. The app does not read the root `sql/` folder (such as `sql/init/i18n/`), so files placed there have no effect.

### SQL format

```sql
INSERT OR IGNORE INTO I18N_RESOURCES (RESOURCE_ID, RESOURCE_KEY, LANG_CODE, RESOURCE_VALUE, CATEGORY, DESCRIPTION, ENTRY_DT)
VALUES
(2569, 'common.save', 'zh', '保存', 'common', 'Save button', datetime('now')),
(2570, 'common.cancel', 'zh', '取消', 'common', 'Cancel button', datetime('now'));
```

### Steps

1. **Find the highest RESOURCE_ID**: `INSERT OR IGNORE` silently drops a row whose id is taken, so always continue after the highest one. Maintainers can use the `/i18n-add` skill. Locally:
   ```bash
   grep -oP "^\(\K[0-9]+(?=, *')" res/sql/dbaccess.sql | sort -n | tail -1
   ```
2. **Add the rows**: the same key gets a different id in each language. Double single quotes (`'It''s'`)
3. **Check**: `project-rules.test.js` in Jest checks that every key has Japanese and English text. Saving the file also checks for duplicate ids
4. **Look in the app**: restart the app, switch to the language and look at the screens

Showing a new language needs more than translations: the code that accepts languages (`normalize_language` in `src/commands/settings.rs` and the language constants in `src/consts.rs`) must change too. The maintainer does that, so sending the translations is enough.

### Validation Checklist

- [ ] Every RESOURCE_ID is above the highest one and unique
- [ ] Single quotes are doubled (`''`)
- [ ] LANG_CODE is consistent
- [ ] The file is still UTF-8
- [ ] The app was restarted and the screens checked

### Common Issues

#### Issue 1: Duplicate ID Error

```
Error: UNIQUE constraint failed: I18N_RESOURCES.RESOURCE_ID
```

**Solution**: Check for duplicate IDs in your SQL file or conflicts with existing IDs.

#### Issue 2: SQL Syntax Error

```
Error: near line 42: syntax error
```

**Solution**: Check for:
- Missing commas between rows
- Trailing comma on last row (remove it)
- Unescaped single quotes

#### Issue 3: Encoding Issues

```
Error: Invalid UTF-8 sequence
```

**Solution**: Ensure your SQL file is saved with UTF-8 encoding.

---

## Submitting Your Translation

### Method 1: GitHub Issue (Recommended)

1. Complete your translation CSV/spreadsheet
2. Go to the original translation request issue
3. Attach your completed file
4. Add any notes or questions

### Method 2: Pull Request (Advanced)

If you're comfortable with Git:

1. Fork the repository
2. Add your translations to `res/sql/dbaccess.sql`
3. Create SQL migration file (maintainer can help)
4. Submit a pull request

### Method 3: Email

Send to: [bonojovi2741@gmail.com](mailto:bonojovi2741@gmail.com)
- Attach your translation file
- Include your language code and any notes

---

## FAQ

### Q: Do I need to translate all keys at once?

**A**: No! You can translate incrementally:
1. Start with critical keys (app title, menu items, buttons)
2. Move to messages and errors
3. Finish with less common strings

### Q: What if I'm not sure about a translation?

**A**:
- Ask questions in the GitHub issue
- Provide multiple translation options
- Note uncertainty so reviewers can help

### Q: Can I improve existing translations?

**A**: Yes! If you find issues with current translations:
1. Submit a translation improvement issue
2. Provide the current translation and your suggested improvement
3. Explain why your version is better

### Q: How do I handle terms that don't exist in my language?

**A**: Options:
1. Use a loan word (e.g., "app" → "アプリ")
2. Describe the concept
3. Ask the community for suggestions

### Q: Will my translation be credited?

**A**: Yes! Contributors are acknowledged in:
- CHANGELOG.md
- Contributors section
- Git commit history

### Q: What if I make a mistake?

**A**: Don't worry! All translations are reviewed:
1. Native speakers review translations
2. Maintainers test in the app
3. Users report issues
4. We iterate and improve

---

## Additional Resources

- **[Contributing Guide](../../../../CONTRIBUTING.md)**
- **[Testing Guide](../../../testing/en/TEST_OVERVIEW.md)**
- **[Installation Guide](../../../user/en/INSTALLATION_GUIDE.md)**
- **[Submit Translation Request](https://github.com/BonoJovi/KakeiBonByRust/issues/new?template=translation.yml)**

---

## Need Help?

- **GitHub Issues**: [Translation Discussion](https://github.com/BonoJovi/KakeiBonByRust/issues?q=label%3Atranslation)
- **Email**: [bonojovi2741@gmail.com](mailto:bonojovi2741@gmail.com)

---

**Thank you for helping make KakeiBon accessible to users worldwide!**

We deeply appreciate your time and effort in contributing translations.

**- The KakeiBon Team**
