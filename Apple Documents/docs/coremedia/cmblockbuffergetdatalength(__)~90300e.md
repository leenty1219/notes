---
title: "CMBlockBufferGetDataLength(_:)"
path: /documentation/coremedia/cmblockbuffergetdatalength(_:)
url: https://developer.apple.com/documentation/coremedia/cmblockbuffergetdatalength(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBlockBufferGetDataLength(_:)

*Function*

Returns the total length of data that’s accessible by a block buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBlockBufferGetDataLength(_ theBuffer: CMBlockBuffer) -> Int
```

## Parameters

- `theBuffer`: `CMBlockBuffer` to examine.

## Return Value

Returns the total data length available via this `CMBlockBuffer`, or zero if it is empty, `NULL` if invalid.

## Discussion

Obtains the total data length reachable via a `CMBlockBuffer`. This total is the sum of the `dataLengths` of the `CMBlockBuffer's` memoryBlocks and buffer references. Note that the `dataLengths` are the portions of those constituents that this `CMBlockBuffer` subscribes to. This `CMBlockBuffer` presents a contiguous range of offsets from zero to its `totalDataLength` as returned by this routine.

## See Also

### Inspecting a Block Buffer

- [`CMBlockBufferGetDataPointer(_:atOffset:lengthAtOffsetOut:totalLengthOut:dataPointerOut:)`](cmblockbuffergetdatapointer(__atoffset_lengthatoffsetout_totallengthout_datapointerout_)~4ee1b0.md) — Gains access to the data represented by a block buffer.
- [`CMBlockBufferIsRangeContiguous(_:atOffset:length:)`](cmblockbufferisrangecontiguous(__atoffset_length_)~4abaa8.md) — Returns a Boolean value that indicates whether the specified range within a block buffer is contiguous.
- [`CMBlockBufferIsEmpty(_:)`](cmblockbufferisempty(__)~ae0183.md) — Returns a Boolean value that indicates whether the buffer is empty.
