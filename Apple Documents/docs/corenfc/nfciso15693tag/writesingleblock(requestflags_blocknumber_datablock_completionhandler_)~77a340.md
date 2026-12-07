---
title: "writeSingleBlock(requestFlags:blockNumber:dataBlock:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/writesingleblock(requestflags:blocknumber:datablock:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/writesingleblock(requestflags:blocknumber:datablock:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# writeSingleBlock(requestFlags:blockNumber:dataBlock:completionHandler:)

*Instance Method*

Sends the Write Single Block command (0x21 command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func writeSingleBlock(requestFlags flags: NFCISO15693RequestFlag, blockNumber: UInt8, dataBlock: Data, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func writeSingleBlock(requestFlags flags: NFCISO15693RequestFlag, blockNumber: UInt8, dataBlock: Data) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Sending Single Block Commands

- [`readSingleBlock(requestFlags:blockNumber:completionHandler:)`](readsingleblock(requestflags_blocknumber_completionhandler_)~5a8755.md) — Sends a Read Single Block command (0x20 command code), as defined in the ISO 15693-3 specification, to the tag.
- [`lockBlock(requestFlags:blockNumber:completionHandler:)`](lockblock(requestflags_blocknumber_completionhandler_)~e7d120.md) — Sends the Lock Block command (0x22 command code), as defined in the ISO 15693-3 specification, to the tag.
