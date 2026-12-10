/* Thin synchronous wrapper over libsmb2 (ps5/Dockerfile) for src/smb.rs: opaque handles, no struct
 * layouts crossing into Rust. libsmb2 contexts are not thread-safe: the caller serializes every call
 * on one context. Returns are 0 / a count, or -errno; km_smb_error gives the context's last message.
 */
#include <errno.h>
#include <fcntl.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

#include <smb2/smb2.h>
#include <smb2/libsmb2.h>

#define KM_SMB_TIMEOUT_S 30

void *km_smb_connect(const char *host, const char *share, const char *user, const char *pass,
                     const char *domain, char *err, size_t err_len);
void km_smb_disconnect(void *ctx);
void km_smb_error(void *ctx, char *buf, size_t len);
int km_smb_stat(void *ctx, const char *path, uint64_t *size, int *is_dir, int64_t *mtime);
void *km_smb_opendir(void *ctx, const char *path);
int km_smb_readdir(void *ctx, void *dir, char *name, size_t name_len, uint64_t *size, int *is_dir, int64_t *mtime);
int km_smb_statvfs(void *ctx, const char *path, uint64_t *total, uint64_t *avail);
void km_smb_closedir(void *ctx, void *dir);
void *km_smb_open(void *ctx, const char *path, uint64_t *size);
int64_t km_smb_pread(void *ctx, void *fh, uint8_t *buf, uint32_t count, uint64_t offset);
void km_smb_close(void *ctx, void *fh);

static void put(char *dst, size_t len, const char *s) {
    if (len == 0) return;
    snprintf(dst, len, "%s", s ? s : "");
}

void *km_smb_connect(const char *host, const char *share, const char *user, const char *pass,
                     const char *domain, char *err, size_t err_len) {
    struct smb2_context *smb2 = smb2_init_context();
    if (!smb2) {
        put(err, err_len, "out of memory");
        return NULL;
    }
    smb2_set_timeout(smb2, KM_SMB_TIMEOUT_S);
    smb2_set_security_mode(smb2, SMB2_NEGOTIATE_SIGNING_ENABLED);
    if (domain && *domain) smb2_set_domain(smb2, domain);
    if (user && *user) {
        smb2_set_user(smb2, user);
        smb2_set_password(smb2, pass ? pass : "");
    } else {
        smb2_set_authentication(smb2, 0); /* guest / anonymous */
    }
    int rc = smb2_connect_share(smb2, host, share, (user && *user) ? user : NULL);
    if (rc < 0) {
        put(err, err_len, smb2_get_error(smb2));
        smb2_destroy_context(smb2);
        return NULL;
    }
    return smb2;
}

void km_smb_disconnect(void *ctx) {
    struct smb2_context *smb2 = ctx;
    if (!smb2) return;
    smb2_disconnect_share(smb2);
    smb2_destroy_context(smb2);
}

void km_smb_error(void *ctx, char *buf, size_t len) {
    put(buf, len, smb2_get_error(ctx));
}

int km_smb_stat(void *ctx, const char *path, uint64_t *size, int *is_dir, int64_t *mtime) {
    struct smb2_stat_64 st;
    int rc = smb2_stat(ctx, path, &st);
    if (rc < 0) return rc;
    *size = st.smb2_size;
    *is_dir = st.smb2_type == SMB2_TYPE_DIRECTORY;
    *mtime = (int64_t)st.smb2_mtime;
    return 0;
}

void *km_smb_opendir(void *ctx, const char *path) {
    return smb2_opendir(ctx, path);
}

/* 1 = an entry (name copied; "." and ".." skipped), 0 = end. */
int km_smb_readdir(void *ctx, void *dir, char *name, size_t name_len, uint64_t *size, int *is_dir, int64_t *mtime) {
    struct smb2dirent *e;
    while ((e = smb2_readdir(ctx, dir)) != NULL) {
        if (!strcmp(e->name, ".") || !strcmp(e->name, "..")) continue;
        put(name, name_len, e->name);
        *size = e->st.smb2_size;
        *is_dir = e->st.smb2_type == SMB2_TYPE_DIRECTORY;
        /* The later of created and modified: a file copied to the share keeps its old mtime but gets a new birth time. */
        *mtime = (int64_t)(e->st.smb2_btime > e->st.smb2_mtime ? e->st.smb2_btime : e->st.smb2_mtime);
        return 1;
    }
    return 0;
}

/* Total and available bytes of the share the path is on. */
int km_smb_statvfs(void *ctx, const char *path, uint64_t *total, uint64_t *avail) {
    struct smb2_statvfs v;
    int rc = smb2_statvfs(ctx, path, &v);
    if (rc < 0) return rc;
    uint64_t unit = v.f_frsize ? v.f_frsize : v.f_bsize;
    *total = v.f_blocks * unit;
    *avail = v.f_bavail * unit;
    return 0;
}

void km_smb_closedir(void *ctx, void *dir) {
    smb2_closedir(ctx, dir);
}

void *km_smb_open(void *ctx, const char *path, uint64_t *size) {
    struct smb2fh *fh = smb2_open(ctx, path, O_RDONLY);
    if (!fh) return NULL;
    struct smb2_stat_64 st;
    if (smb2_fstat(ctx, fh, &st) < 0) {
        smb2_close(ctx, fh);
        return NULL;
    }
    *size = st.smb2_size;
    return fh;
}

/* Reads up to `count` bytes at `offset`, in the server's max-read-size pieces; fewer only at EOF. */
int64_t km_smb_pread(void *ctx, void *fh, uint8_t *buf, uint32_t count, uint64_t offset) {
    uint32_t max = smb2_get_max_read_size(ctx);
    if (max == 0) max = 65536;
    uint32_t done = 0;
    while (done < count) {
        uint32_t want = count - done < max ? count - done : max;
        int n = smb2_pread(ctx, fh, buf + done, want, offset + done);
        if (n < 0) return done ? (int64_t)done : n;
        if (n == 0) break;
        done += (uint32_t)n;
    }
    return done;
}

void km_smb_close(void *ctx, void *fh) {
    smb2_close(ctx, fh);
}
