---
title: "lockBlock(requestFlags:blockNumber:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/lockblock(requestflags:blocknumber:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/lockblock(requestflags:blocknumber:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# lockBlock(requestFlags:blockNumber:completionHandler:)

*Instance Method*

Sends the Lock Block command (0x22 command code), as defined in the ISO 15693-3 specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func lockBlock(requestFlags flags: NFCISO15693RequestFlag, blockNumber: UInt8, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func lockBlock(requestFlags flags: NFCISO15693RequestFlag, blockNumber: UInt8) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Sending Single Block Commands

- [`readSingleBlock(requestFlags:blockNumber:completionHandler:)`](readsingleblock(requestflags_blocknumber_completionhandler_)~5a8755.md) — Sends a Read Single Block command (0x20 command code), as defined in the ISO 15693-3 specification, to the tag.
- [`writeSingleBlock(requestFlags:blockNumber:dataBlock:completionHandler:)`](writesingleblock(requestflags_blocknumber_datablock_completionhandler_)~77a340.md) — Sends the Write Single Block command (0x21 command code), as defined in the ISO 15693-3 specification, to the tag.
