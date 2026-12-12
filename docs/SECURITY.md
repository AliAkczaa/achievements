# Security notes

- The mod is local-only. There is no runtime network client, account, updater, or external process invocation.
- The hook only observes existing game achievement reports and forwards the original request unchanged. It does not create achievement requests.
- Capture remains disabled unless executable/provider identity, PE structure, exports, import slots, and hashes pass validation. Ambiguous candidates fail closed; partial hook installation is rolled back where possible.
- Unsafe code is limited to Windows FFI, guarded reads of the game's request buffer, and conditional import-table updates. Static tests cover parsing, validation, and rollback paths; they are not a third-party security audit.
- Progress/configuration remain local. The runtime uses a process mutex and atomic file replacement to avoid conflicting writers and torn writes.
- The public source/default DLL omit third-party achievement artwork. The optional local-art build does not grant redistribution rights.
