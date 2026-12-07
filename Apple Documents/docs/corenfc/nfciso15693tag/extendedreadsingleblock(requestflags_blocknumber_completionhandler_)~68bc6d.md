---
title: "extendedReadSingleBlock(requestFlags:blockNumber:completionHandler:)"
path: /documentation/corenfc/nfciso15693tag/extendedreadsingleblock(requestflags:blocknumber:completionhandler:)
url: https://developer.apple.com/documentation/corenfc/nfciso15693tag/extendedreadsingleblock(requestflags:blocknumber:completionhandler:)
kind: method
module: Core NFC
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+"
---

# extendedReadSingleBlock(requestFlags:blockNumber:completionHandler:)

*Instance Method*

Sends the Extended Read Single Block command (0x30 command code), as defined in the NFC Forum Type 5 tag specification, to the tag.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+

```swift
func extendedReadSingleBlock(requestFlags flags: NFCISO15693RequestFlag, blockNumber: Int, completionHandler: @escaping @Sendable (Data, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func extendedReadSingleBlock(requestFlags flags: NFCISO15693RequestFlag, blockNumber: Int) async throws -> Data
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Discussion

## See Also

### Sending Extended Commands

- [`extendedWriteSingleBlock(requestFlags:blockNumber:dataBlock:completionHandler:)`](extendedwritesingleblock(requestflags_blocknumber_datablock_completionhandler_)~3f8ea1.md) — Sends the Extended Write Single Block command (0x31 command code), as defined in the NFC Forum Type 5 tag specification, to the tag.
- [`extendedLockBlock(requestFlags:blockNumber:completionHandler:)`](extendedlockblock(requestflags_blocknumber_completionhandler_)~152709.md) — Sends the Extended Lock Single Block command (0x32 command code), as defined in the NFC Forum Type 5 tag specification, to the tag.
- [`extendedReadMultipleBlocks(requestFlags:blockRange:completionHandler:)`](extendedreadmultipleblocks(requestflags_blockrange_completionhandler_)~4736f5.md) — Sends the Extended Read Multiple Block command (0x33 command code), as defined in the NFC Forum Type 5 tag specification, to the tag.
