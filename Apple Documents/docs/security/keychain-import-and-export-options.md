---
title: "Keychain Import and Export Options"
path: /documentation/security/keychain-import-and-export-options
url: https://developer.apple.com/documentation/security/keychain-import-and-export-options
kind: collectionGroup
module: Security
---

# Keychain Import and Export Options

*API Collection*

Use these constants when you pass dictionary-based arguments to import and export functions.

## Topics

### Constants

- [`kSecImportExportPassphrase`](ksecimportexportpassphrase.md) — A passphrase (represented by a `CFStringRef` object) to be used when exporting to or importing from PKCS#12 format.
- [`kSecImportExportKeychain`](ksecimportexportkeychain.md) — A keychain represented by a SecKeychainRef to be used as the target when importing or exporting.
- [`kSecImportExportAccess`](ksecimportexportaccess.md) — An initial access control list represented by a [`SecAccess`](secaccess.md) object.
