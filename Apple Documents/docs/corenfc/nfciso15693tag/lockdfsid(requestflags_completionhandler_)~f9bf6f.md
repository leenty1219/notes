---
title: "lockDFSID(requestFlags:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/lockdfsid(requestflags:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/lockdfsid(requestflags:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0)"
---

# lockDFSID(requestFlags:completionHandler:)

*Instance Method*

Sends the Lock DSFID command (0x2A command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+ (deprecated 14.0), iPadOS 13.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0)

```swift
func lockDFSID(requestFlags flags: NFCISO15693RequestFlag, completionHandler: @escaping ((any Error)?) -> Void)
```

## See Also

### Sending Data Storage Format Identifier Commands

- [`writeDSFID(requestFlags:dsfid:completionHandler:)`](writedsfid(requestflags_dsfid_completionhandler_)~45b2c7.md) — Sends the Write DSFID command (0x29 command code), as defined in the ISO 15693-3 specification, to the tag.
