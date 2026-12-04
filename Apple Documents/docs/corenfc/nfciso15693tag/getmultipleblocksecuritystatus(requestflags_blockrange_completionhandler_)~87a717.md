---
title: "getMultipleBlockSecurityStatus(requestFlags:blockRange:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/getmultipleblocksecuritystatus(requestflags:blockrange:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/getmultipleblocksecuritystatus(requestflags:blockrange:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# getMultipleBlockSecurityStatus(requestFlags:blockRange:completionHandler:)

*Instance Method*

Sends the Get Multiple Block Security Status command (0x2C command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func getMultipleBlockSecurityStatus(requestFlags flags: NFCISO15693RequestFlag, blockRange: NSRange, completionHandler: @escaping @Sendable ([NSNumber], (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func getMultipleBlockSecurityStatus(requestFlags flags: NFCISO15693RequestFlag, blockRange: NSRange) async throws -> [NSNumber]
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Sending Multi-block Commands

- [`readMultipleBlocks(requestFlags:blockRange:completionHandler:)`](readmultipleblocks(requestflags_blockrange_completionhandler_)~3dcf58.md) — Sends the Read Multiple Blocks command (0x23 command code), as defined in the ISO 15693-3 specification, to the tag.
- [`writeMultipleBlocks(requestFlags:blockRange:dataBlocks:completionHandler:)`](writemultipleblocks(requestflags_blockrange_datablocks_completionhandler_)~ee3934.md) — Sends the Write Multiple Blocks command (0x24 command code), as defined in the ISO 15693-3 specification, to the tag.
