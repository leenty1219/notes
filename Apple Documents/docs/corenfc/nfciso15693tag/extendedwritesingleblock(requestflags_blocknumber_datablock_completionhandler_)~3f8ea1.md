---
title: "extendedWriteSingleBlock(requestFlags:blockNumber:dataBlock:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/extendedwritesingleblock(requestflags:blocknumber:datablock:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/extendedwritesingleblock(requestflags:blocknumber:datablock:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# extendedWriteSingleBlock(requestFlags:blockNumber:dataBlock:completionHandler:)

*Instance Method*

Sends the Extended Write Single Block command (0x31 command code), as defined in the NFC Forum Type 5 tag specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func extendedWriteSingleBlock(requestFlags flags: NFCISO15693RequestFlag, blockNumber: Int, dataBlock: Data, completionHandler: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func extendedWriteSingleBlock(requestFlags flags: NFCISO15693RequestFlag, blockNumber: Int, dataBlock: Data) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## See Also

### Sending Extended Commands

- [`extendedReadSingleBlock(requestFlags:blockNumber:completionHandler:)`](extendedreadsingleblock(requestflags_blocknumber_completionhandler_)~68bc6d.md) — Sends the Extended Read Single Block command (0x30 command code), as defined in the NFC Forum Type 5 tag specification, to the tag.
- [`extendedLockBlock(requestFlags:blockNumber:completionHandler:)`](extendedlockblock(requestflags_blocknumber_completionhandler_)~152709.md) — Sends the Extended Lock Single Block command (0x32 command code), as defined in the NFC Forum Type 5 tag specification, to the tag.
- [`extendedReadMultipleBlocks(requestFlags:blockRange:completionHandler:)`](extendedreadmultipleblocks(requestflags_blockrange_completionhandler_)~4736f5.md) — Sends the Extended Read Multiple Block command (0x33 command code), as defined in the NFC Forum Type 5 tag specification, to the tag.
