---
title: "CMBlockBufferIsRangeContiguous(_:atOffset:length:)"
path: /documentation/coremedia/cmblockbufferisrangecontiguous(_:atoffset:length:)
url: https://developer.apple.com/documentation/coremedia/cmblockbufferisrangecontiguous(_:atoffset:length:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBlockBufferIsRangeContiguous(_:atOffset:length:)

*Function*

Returns a Boolean value that indicates whether the specified range within a block buffer is contiguous.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBlockBufferIsRangeContiguous(_ theBuffer: CMBlockBuffer, atOffset offset: Int, length: Int) -> Bool
```

## Parameters

- `theBuffer`: `CMBlockBuffer` to examine. Must not be `NULL`.
- `offset`: Offset within the buffer’s offset range.
- `length`: Desired number of bytes to access at offset. If zero, the number of bytes available at offset (dataLength – offset), contiguous or not, is used.

## Return Value

Returns true if the specified range is contiguous within the `CMBlockBuffer`, false otherwise. Also returns false if the `CMBlockBuffer` is `NULL` or empty.

## Discussion

Determines whether the specified range within the given `CMBlockBuffer` is contiguous. If `CMBlockBufferGetDataPointer`() were called with the same parameters, the returned pointer would address the desired number of bytes.

## See Also

### Inspecting a Block Buffer

- [`CMBlockBufferGetDataPointer(_:atOffset:lengthAtOffsetOut:totalLengthOut:dataPointerOut:)`](cmblockbuffergetdatapointer(__atoffset_lengthatoffsetout_totallengthout_datapointerout_)~4ee1b0.md) — Gains access to the data represented by a block buffer.
- [`CMBlockBufferGetDataLength(_:)`](cmblockbuffergetdatalength(__)~90300e.md) — Returns the total length of data that’s accessible by a block buffer.
- [`CMBlockBufferIsEmpty(_:)`](cmblockbufferisempty(__)~ae0183.md) — Returns a Boolean value that indicates whether the buffer is empty.
