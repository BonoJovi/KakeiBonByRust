// The rules in CLAUDE.md that can be checked by reading the sources
/**
 * These rules used to depend on whoever edits the code remembering them:
 *   - SQL lives in src/sql_queries.rs
 *   - every i18n key a screen uses is seeded, in both ja and en
 *   - ES module imports carry the .js extension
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

test('should keep SQL in sql_queries.rs when the production Rust sources are read', () => {
    const SQL = /"[^"]*\b(SELECT\s[^"]*\bFROM|INSERT\s+(OR\s+\w+\s+)?INTO|UPDATE\s+\w+\s+SET|DELETE\s+FROM)\b/g;
    // Existing exceptions. db.rs holds the schema migrations; the others build
    // SQL from validated identifiers or optional filters. Lower a number when
    // one is moved out; do not raise it.
    const ALLOWED = { 'src/services/aggregation.rs': 3, 'src/services/encryption.rs': 2, 'src/services/transaction.rs': 3 };
    const isExempt = (f) => f === 'src/sql_queries.rs' || f === 'src/db.rs' || /test|latent_audit/.test(f);

    const found = {};
    for (const file of filesUnder('src', '.rs').filter((f) => !isExempt(f))) {
        const production = stripComments(read(file).split('#[cfg(test)]')[0]);
        const count = (production.match(SQL) ?? []).length;
        if (count > 0) found[file] = count;
    }
    expect(found).toEqual(ALLOWED);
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
