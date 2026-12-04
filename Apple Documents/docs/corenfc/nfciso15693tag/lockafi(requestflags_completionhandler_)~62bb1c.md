---
title: "lockAFI(requestFlags:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/lockafi(requestflags:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/lockafi(requestflags:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# lockAFI(requestFlags:completionHandler:)

*Instance Method*

Sends the Lock AFI command (0x28 command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func lockAFI(requestFlags flags: NFCISO15693RequestFlag, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func lockAFI(requestFlags flags: NFCISO15693RequestFlag) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Sending Application Family Identifier Commands

- [`writeAFI(requestFlags:afi:completionHandler:)`](writeafi(requestflags_afi_completionhandler_)~4eef9d.md) — Sends the Write AFI command (0x27 command code), as defined in the ISO 15693-3 specification, to the tag.
