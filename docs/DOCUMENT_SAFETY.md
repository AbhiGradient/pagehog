# Document Safety

Goal: a Pagehog operation can fail, crash or be cancelled and the user's original PDFs are still byte-for-byte intact, and no half-written output is left behind.

## Rules

1. Source documents are only ever opened for reading.
2. Every output goes through `SafeOutput` (`crates/pagehog-core/src/safe_output.rs`). No module writes a destination path directly.
3. Output is written to a hidden temp file `.pagehog-*.tmp` in the destination folder (same volume, so the final rename is atomic).
4. The temp file is flushed and synced, then **reopened and verified** by the engine registry before it is allowed to become the destination. Verification checks that it parses, has at least one page and, where the operation knows it, the exact expected page count.
5. Only after verification is the temp file renamed to the destination.
6. If anything fails (writer error, verification failure, cancellation) the temp file is deleted and the destination is not created or changed.

## Overwrite policy

| Situation | Result |
|---|---|
| Destination is a source document, or any alias of one (same file by identity, including hard links) | Refused with `SourceOverwriteRefused`, even if replacement was requested |
| Destination exists, default policy `Refuse` | Refused with `OutputExists`, existing file untouched. The rename itself uses a no-clobber call, so a file that appears during the write is also protected |
| Destination exists, policy `ReplaceExisting` | Replaced atomically. The UI must obtain explicit user confirmation before choosing this policy |
| Destination folder missing, or destination is a folder | Refused with `InvalidInput` before anything is written |
| Folder not writable | `Io` error before any work starts |

Identity is checked with the operating system's file identity, not by comparing path strings, so different spellings, case differences and hard links are all caught.

## Windows notes

Atomic replace and no-clobber rename are provided by the `tempfile` crate through the Windows file APIs. This behavior has not been tested on Windows yet (`docs/WINDOWS.md`). Antivirus or cloud-sync clients can briefly lock a freshly written file; retry-with-backoff on a sharing violation is a planned hardening item for Block 4.

## Known limitation

If the process is killed between creating the temp file and finishing, a `.pagehog-*.tmp` file can remain in the destination folder. It is hidden-prefixed and harmless, and a cleanup sweep is planned for Block 4. The application's own temp directory is cleared at startup.

## Verified by

`cargo test -p pagehog-core --test safe_output`: source hash unchanged after successful output; source and alias overwrite refused; existing file protected; late-appearing destination protected; failed verification, wrong page count and failing writer all leave no output and no temp file; missing folder; folder as destination; read-only folder (skipped when running as root, see `TESTING.md`).
