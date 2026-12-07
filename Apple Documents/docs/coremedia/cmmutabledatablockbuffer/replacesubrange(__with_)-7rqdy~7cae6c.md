---
title: "replaceSubrange(_:with:)"
path: /documentation/coremedia/cmmutabledatablockbuffer/replacesubrange(_:with:)-7rqdy
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/replacesubrange(_:with:)-7rqdy
kind: method
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# replaceSubrange(_:with:)

*Instance Method*

Replace a range of bytes in the block buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
mutating func replaceSubrange(_ range: Range<Int>, with bytes: UnsafeRawBufferPointer)
```

## Parameters

- `range`: Range of bytes to replace within this buffer. The count of this range must match the count of `bytes`.
- `bytes`: The replacement data.

## Discussion

This function also works if the range covers non-contiguous regions of memory.
