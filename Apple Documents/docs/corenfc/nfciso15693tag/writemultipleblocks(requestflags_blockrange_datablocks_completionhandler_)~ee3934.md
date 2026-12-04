---
title: "writeMultipleBlocks(requestFlags:blockRange:dataBlocks:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/writemultipleblocks(requestflags:blockrange:datablocks:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/writemultipleblocks(requestflags:blockrange:datablocks:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# writeMultipleBlocks(requestFlags:blockRange:dataBlocks:completionHandler:)

*Instance Method*

Sends the Write Multiple Blocks command (0x24 command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func writeMultipleBlocks(requestFlags flags: NFCISO15693RequestFlag, blockRange: NSRange, dataBlocks: [Data], completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func writeMultipleBlocks(requestFlags flags: NFCISO15693RequestFlag, blockRange: NSRange, dataBlocks: [Data]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Sending Multi-block Commands

- [`readMultipleBlocks(requestFlags:blockRange:completionHandler:)`](readmultipleblocks(requestflags_blockrange_completionhandler_)~3dcf58.md) — Sends the Read Multiple Blocks command (0x23 command code), as defined in the ISO 15693-3 specification, to the tag.
- [`getMultipleBlockSecurityStatus(requestFlags:blockRange:completionHandler:)`](getmultipleblocksecuritystatus(requestflags_blockrange_completionhandler_)~87a717.md) — Sends the Get Multiple Block Security Status command (0x2C command code), as defined in the ISO 15693-3 specification, to the tag.
