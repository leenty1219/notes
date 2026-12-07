---
title: "readMultipleBlocks(requestFlags:blockRange:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/readmultipleblocks(requestflags:blockrange:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/readmultipleblocks(requestflags:blockrange:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# readMultipleBlocks(requestFlags:blockRange:completionHandler:)

*Instance Method*

Sends the Read Multiple Blocks command (0x23 command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func readMultipleBlocks(requestFlags flags: NFCISO15693RequestFlag, blockRange: NSRange, completionHandler: @escaping @Sendable ([Data], (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func readMultipleBlocks(requestFlags flags: NFCISO15693RequestFlag, blockRange: NSRange) async throws -> [Data]
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Sending Multi-block Commands

- [`writeMultipleBlocks(requestFlags:blockRange:dataBlocks:completionHandler:)`](writemultipleblocks(requestflags_blockrange_datablocks_completionhandler_)~ee3934.md) — Sends the Write Multiple Blocks command (0x24 command code), as defined in the ISO 15693-3 specification, to the tag.
- [`getMultipleBlockSecurityStatus(requestFlags:blockRange:completionHandler:)`](getmultipleblocksecuritystatus(requestflags_blockrange_completionhandler_)~87a717.md) — Sends the Get Multiple Block Security Status command (0x2C command code), as defined in the ISO 15693-3 specification, to the tag.
