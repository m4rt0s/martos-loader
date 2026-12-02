/* app.db access: one parameterized statement (snd0info, register.rs set_snd0info; the tile's row
 * count, tile_in_app_db) and the title id list (is_registered, km_sqlite_title_ids). Port of ShadowMountPlus sm_appdb.c: an open that never creates, a busy
 * timeout since the system holds app.db open, ?1 bound as text. */
#include <stdio.h>
#include <string.h>
#include "sqlite3.h"

/* Returns the rows changed, the first column of the first row for a query (SELECT COUNT(*)),
 * or -1 with sqlite's message in err. */
int km_sqlite_exec1(const char *path, const char *sql, const char *arg, char *err, size_t errlen) {
    sqlite3 *db = NULL;
    sqlite3_stmt *st = NULL;
    int ret = -1;
    if (errlen)
        err[0] = '\0';
    int rc = sqlite3_open_v2(path, &db, SQLITE_OPEN_READWRITE, NULL);
    if (rc == SQLITE_OK) {
        sqlite3_busy_timeout(db, 3000);
        rc = sqlite3_prepare_v2(db, sql, -1, &st, NULL);
    }
    if (rc == SQLITE_OK)
        rc = sqlite3_bind_text(st, 1, arg, -1, SQLITE_TRANSIENT);
    if (rc == SQLITE_OK) {
        rc = sqlite3_step(st);
        if (rc == SQLITE_DONE)
            ret = sqlite3_changes(db);
        else if (rc == SQLITE_ROW)
            ret = sqlite3_column_int(st, 0);
    }
    if (ret < 0 && errlen)
        snprintf(err, errlen, "%s (%d)", db ? sqlite3_errmsg(db) : "out of memory", rc);
    sqlite3_finalize(st);
    sqlite3_close(db);
    return ret;
}

/* SMP sm_appdb.c's title list: SELECT DISTINCT titleId FROM tbl_contentinfo WHERE titleId != '',
 * read-only, written to buf as "TID,TID,..." (NUL-terminated). Returns the row count, or -1 with the
 * error in err (also when buf is too small). One try with SMP's 250 ms busy timeout: the callers
 * fall back to a byte search of app.db. */
int km_sqlite_title_ids(const char *path, char *buf, size_t buflen, char *err, size_t errlen) {
    sqlite3 *db = NULL;
    sqlite3_stmt *st = NULL;
    int n = 0;
    size_t len = 0;
    if (errlen)
        err[0] = '\0';
    if (!buflen)
        return -1;
    buf[0] = '\0';
    int rc = sqlite3_open_v2(path, &db, SQLITE_OPEN_READONLY, NULL);
    if (rc == SQLITE_OK) {
        sqlite3_busy_timeout(db, 250);
        rc = sqlite3_prepare_v2(db, "SELECT DISTINCT titleId FROM tbl_contentinfo WHERE titleId != ''", -1, &st, NULL);
    }
    while (rc == SQLITE_OK && (rc = sqlite3_step(st)) == SQLITE_ROW) {
        const char *t = (const char *)sqlite3_column_text(st, 0);
        if (!t) {
            rc = SQLITE_NOMEM;
            break;
        }
        size_t tl = strlen(t);
        if (len + tl + 2 > buflen) {
            rc = SQLITE_FULL;
            break;
        }
        if (len)
            buf[len++] = ',';
        memcpy(buf + len, t, tl);
        len += tl;
        buf[len] = '\0';
        n++;
        rc = SQLITE_OK;
    }
    if (rc != SQLITE_DONE) {
        if (errlen)
            snprintf(err, errlen, "%s (%d)", rc == SQLITE_FULL ? "buffer too small" : db ? sqlite3_errmsg(db) : "out of memory", rc);
        n = -1;
    }
    sqlite3_finalize(st);
    sqlite3_close(db);
    return n;
}
