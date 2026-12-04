---
title: "writeDSFID(requestFlags:dsfid:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/writedsfid(requestflags:dsfid:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/writedsfid(requestflags:dsfid:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# writeDSFID(requestFlags:dsfid:completionHandler:)

*Instance Method*

Sends the Write DSFID command (0x29 command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func writeDSFID(requestFlags flags: NFCISO15693RequestFlag, dsfid: UInt8, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func writeDSFID(requestFlags flags: NFCISO15693RequestFlag, dsfid: UInt8) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Sending Data Storage Format Identifier Commands

- [`lockDFSID(requestFlags:completionHandler:)`](lockdfsid(requestflags_completionhandler_)~f9bf6f.md) — Sends the Lock DSFID command (0x2A command code), as defined in the ISO 15693-3 specification, to the tag. *(deprecated)*
