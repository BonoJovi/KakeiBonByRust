// The rules in CLAUDE.md that can be checked by reading the sources
/**
 * These rules used to depend on whoever edits the code remembering them:
 *   - SQL lives in src/sql_queries.rs
 *   - every i18n key a screen uses is seeded, in both ja and en
 *   - ES module imports carry the .js extension
 *   - constants and Rust tests live in their own files
 *   - JavaScript names use camelCase
 *   - files stay under the split limit
 * (No unwrap() in production Rust is checked with clippy::unwrap_used, and
 * unique RESOURCE_IDs by a Rust test.)
 */

import { readFileSync, readdirSync } from 'fs';
import { fileURLToPath } from 'url';
import { dirname, join, relative } from 'path';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '../..');

const filesUnder = (dir, ext) => readdirSync(join(ROOT, dir), { recursive: true, withFileTypes: true })
    .filter((e) => e.isFile() && e.name.endsWith(ext))
    .map((e) => relative(ROOT, join(e.parentPath, e.name)).replaceAll('\\', '/'))
    .sort();
const read = (file) => readFileSync(join(ROOT, file), 'utf8');
const stripComments = (src) => src.replace(/\/\*[\s\S]*?\*\//g, '').replace(/(^|[^:])\/\/.*$/gm, '$1');

const jsFiles = filesUnder('res/js', '.js');
const productionRustFiles = filesUnder('src', '.rs').filter((f) => !/test|latent_audit/.test(f));
// The file up to its inline test module. A `#[cfg(test)] mod x;` line does not end it.
const TEST_MODULE = /^#\[cfg\(test\)\]\n(?:#\[.*\]\n)*mod \w+ \{/m;
const productionPart = (src) => src.split(TEST_MODULE)[0];

const countMatches = (files, pattern, prepare = (src) => src) => {
    const found = {};
    for (const file of files) {
        const count = (prepare(read(file)).match(pattern) ?? []).length;
        if (count > 0) found[file] = count;
    }
    return found;
};

test('should keep SQL in sql_queries.rs when the production Rust sources are read', () => {
    const SQL = /"[^"]*\b(SELECT\s[^"]*\bFROM|INSERT\s+(OR\s+\w+\s+)?INTO|UPDATE\s+\w+\s+SET|DELETE\s+FROM)\b/g;
    // Existing exceptions. db.rs holds the schema migrations; the others build
    // SQL from validated identifiers or optional filters. Lower a number when
    // one is moved out; do not raise it.
    const ALLOWED = { 'src/services/aggregation.rs': 3, 'src/services/encryption.rs': 2, 'src/services/transaction.rs': 3 };
    const files = productionRustFiles.filter((f) => f !== 'src/sql_queries.rs' && f !== 'src/db.rs');
    expect(countMatches(files, SQL, (src) => stripComments(productionPart(src)))).toEqual(ALLOWED);
});

test('should have ja and en text for every i18n key when the screens are read', () => {
    const seeded = new Map();
    for (const [, key, lang] of read('res/sql/dbaccess.sql').matchAll(/\(\s*\d+\s*,\s*'([^']+)'\s*,\s*'(ja|en)'/g)) {
        seeded.set(key, (seeded.get(key) ?? new Set()).add(lang));
    }
    expect(seeded.size).toBeGreaterThan(0);

    const missing = [...seeded].filter(([, langs]) => langs.size < 2).map(([key]) => `${key} (one language only)`);
    const check = (file, src, pattern) => {
        for (const [, key] of src.matchAll(pattern)) {
            if (!key.includes('${') && !seeded.has(key)) missing.push(`${key} (${file})`);
        }
    };
    for (const file of filesUnder('res', '.html')) check(file, read(file), /data-i18n(?:-[a-z]+)*="([^"]+)"/g);
    for (const file of jsFiles) {
        const src = stripComments(read(file));
        check(file, src, /data-i18n(?:-[a-z]+)*="([^"]+)"/g);
        check(file, src, /\bi18n\.t\(\s*['"]([^'"]+)['"]/g);
    }
    expect(missing).toEqual([]);
});

test('should import with the .js extension when the screen scripts are read', () => {
    const found = [];
    for (const file of jsFiles) {
        for (const [, path] of stripComments(read(file)).matchAll(/(?:\bfrom|\bimport)\s*\(?\s*['"](\.[^'"]+)['"]/g)) {
            if (!path.endsWith('.js')) found.push(`${file}: ${path}`);
        }
    }
    expect(found).toEqual([]);
});

// The numbers below are what existed when each rule was written (2026-12).
// Lower them when a definition moves to its place; do not raise them.

const CONSTANT_FILES = [
    'src/consts.rs', 'src/sql_queries.rs', 'src/api_error.rs', 'res/js/consts.js', 'res/js/html-files.js',
];

test('should define constants in consts.rs when the production Rust sources are read', () => {
    const files = productionRustFiles.filter((f) => !CONSTANT_FILES.includes(f));
    expect(countMatches(files, /^\s*(?:pub(?:\(\w+\))? )?const [A-Z]/gm, productionPart)).toEqual({
        'src/db.rs': 2,
        'src/security.rs': 2,
        'src/services/account.rs': 3,
        'src/services/aggregation.rs': 1,
        'src/services/category.rs': 2,
        'src/services/manufacturer.rs': 1,
        'src/services/product.rs': 1,
        'src/services/recurring.rs': 2,
        'src/services/shop.rs': 1,
        'src/services/transaction.rs': 3,
        'src/services/user_management.rs': 2,
        'src/settings.rs': 1,
    });
});

test('should define constants in consts.js when the screen scripts are read', () => {
    const files = jsFiles.filter((f) => !CONSTANT_FILES.includes(f));
    expect(countMatches(files, /^(?:export )?const [A-Z][A-Z0-9_]* =/gm)).toEqual({
        'res/js/aggregation-common.js': 2,
        'res/js/category-management.js': 3,
        'res/js/confirm-dialog.js': 1,
        'res/js/dashboard.js': 1,
        'res/js/manufacturer-management.js': 1,
        'res/js/master-crud.js': 1,
        'res/js/menu.js': 2,
        'res/js/period.js': 1,
        'res/js/product-management.js': 2,
        'res/js/toast.js': 8,
        'res/js/transaction-detail-management.js': 2,
        'res/js/transaction-management.js': 2,
        'res/js/validation-display.js': 4,
    });
});

test('should define enums and data structs in src/types when the production Rust sources are read', () => {
    const files = productionRustFiles.filter((f) => !f.startsWith('src/types/'));
    const TYPE = /^(?:pub(?:\(\w+\))? )?(?:struct|enum) (?!\w*Service\b)\w+/gm;
    expect(countMatches(files, TYPE, productionPart)).toEqual({
        'src/api_error.rs': 1,
        'src/crypto.rs': 2,
        'src/db.rs': 2,
        'src/lib.rs': 1,
        'src/security.rs': 1,
        'src/services/account.rs': 5,
        'src/services/aggregation.rs': 12,
        'src/services/auth.rs': 2,
        'src/services/category.rs': 3,
        'src/services/encryption.rs': 2,
        'src/services/holiday.rs': 1,
        'src/services/i18n.rs': 1,
        'src/services/manufacturer.rs': 3,
        'src/services/master_data.rs': 1,
        'src/services/product.rs': 4,
        'src/services/recurring.rs': 9,
        'src/services/session.rs': 3,
        'src/services/shop.rs': 3,
        'src/services/transaction.rs': 16,
        'src/services/user_management.rs': 2,
        'src/settings.rs': 3,
    });
});

test('should keep Rust tests out of production files when the sources are read', () => {
    expect(countMatches(productionRustFiles, /^\s*#\[(?:tokio::)?test\]/gm)).toEqual({
        'src/api_error.rs': 11,
        'src/db.rs': 26,
        'src/lib.rs': 16,
        'src/services/account.rs': 43,
        'src/services/category.rs': 31,
        'src/services/holiday.rs': 22,
        'src/services/i18n.rs': 8,
        'src/services/like_escape.rs': 7,
        'src/services/manufacturer.rs': 20,
        'src/services/master_data.rs': 4,
        'src/services/period.rs': 25,
        'src/services/product.rs': 36,
        'src/services/recurring.rs': 57,
        'src/services/session.rs': 9,
        'src/services/shop.rs': 21,
        'src/services/transaction.rs': 108,
        'src/settings.rs': 12,
        'src/sql_queries.rs': 3,
    });
});

test('should name variables and functions in camelCase when the screen scripts are read', () => {
    const found = [];
    for (const file of jsFiles) {
        for (const [, name] of stripComments(read(file)).matchAll(/\b(?:const|let|var|function)\s+([A-Za-z_$][\w$]*)/g)) {
            if (!/^_?[a-z][A-Za-z0-9]*$|^[A-Z][A-Z0-9_]*$/.test(name)) found.push(`${file}: ${name}`);
        }
    }
    expect(found).toEqual([]);
});

test('should stay under the split limit when the code lines of each file are counted', () => {
    const LIMIT = 800;
    // Files already over the limit, with a little room for fixes. Split the
    // file rather than raise its number, and remove it once it is under LIMIT.
    const OVER_LIMIT = {
        'src/lib.rs': 2100,
        'src/services/transaction.rs': 1700,
        'src/services/aggregation.rs': 1100,
        'src/services/recurring.rs': 1000,
        'src/services/category.rs': 900,
        'res/js/transaction-management.js': 1300,
        'res/js/transaction-detail-management.js': 900,
        'res/js/category-management.js': 900,
        'res/js/dashboard.js': 900,
    };
    // Lists of definitions are searched, not read from top to bottom.
    const isDefinitionList = (f) => CONSTANT_FILES.includes(f) || f.startsWith('src/types/');
    const codeLines = (src) => src.replace(/\/\*[\s\S]*?\*\//g, '').split('\n')
        .filter((line) => line.trim() !== '' && !line.trim().startsWith('//')).length;

    const tooLong = [];
    for (const file of [...productionRustFiles, ...jsFiles].filter((f) => !isDefinitionList(f))) {
        const count = codeLines(productionPart(read(file)));
        const limit = OVER_LIMIT[file] ?? LIMIT;
        if (count > limit) tooLong.push(`${file}: ${count} lines (limit ${limit})`);
        if (file in OVER_LIMIT && count <= LIMIT) tooLong.push(`${file}: under ${LIMIT} now, remove it from OVER_LIMIT`);
    }
    expect(tooLong).toEqual([]);
});
