---
title: "CMBlockBufferIsEmpty(_:)"
path: /documentation/coremedia/cmblockbufferisempty(_:)
url: https://developer.apple.com/documentation/coremedia/cmblockbufferisempty(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBlockBufferIsEmpty(_:)

*Function*

Returns a Boolean value that indicates whether the buffer is empty.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBlockBufferIsEmpty(_ theBuffer: CMBlockBuffer) -> Bool
```

## Parameters

- `theBuffer`: `CMBlockBuffer` to examine. Must not be `NULL`.

## Return Value

False if the `CMBlockBuffer` is `NULL`.

## Discussion

Determines whether the given `CMBlockBuffer` is empty, i.e., devoid of any `memoryBlocks` or `CMBlockBuffer` references. Note that a `CMBlockBuffer` containing a not-yet allocated `memoryBlock` is not considered empty.

## See Also

### Inspecting a Block Buffer

- [`CMBlockBufferGetDataPointer(_:atOffset:lengthAtOffsetOut:totalLengthOut:dataPointerOut:)`](cmblockbuffergetdatapointer(__atoffset_lengthatoffsetout_totallengthout_datapointerout_)~4ee1b0.md) — Gains access to the data represented by a block buffer.
- [`CMBlockBufferGetDataLength(_:)`](cmblockbuffergetdatalength(__)~90300e.md) — Returns the total length of data that’s accessible by a block buffer.
- [`CMBlockBufferIsRangeContiguous(_:atOffset:length:)`](cmblockbufferisrangecontiguous(__atoffset_length_)~4abaa8.md) — Returns a Boolean value that indicates whether the specified range within a block buffer is contiguous.
