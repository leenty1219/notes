---
title: "writeAFI(requestFlags:afi:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/writeafi(requestflags:afi:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/writeafi(requestflags:afi:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# writeAFI(requestFlags:afi:completionHandler:)

*Instance Method*

Sends the Write AFI command (0x27 command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func writeAFI(requestFlags flags: NFCISO15693RequestFlag, afi: UInt8, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func writeAFI(requestFlags flags: NFCISO15693RequestFlag, afi: UInt8) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Sending Application Family Identifier Commands

- [`lockAFI(requestFlags:completionHandler:)`](lockafi(requestflags_completionhandler_)~62bb1c.md) — Sends the Lock AFI command (0x28 command code), as defined in the ISO 15693-3 specification, to the tag.
