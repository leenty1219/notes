---
title: "withContiguousMutableStorageIfAvailable(in:_:)"
path: /documentation/coremedia/cmmutabledatablockbuffer/withcontiguousmutablestorageifavailable(in:_:)
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/withcontiguousmutablestorageifavailable(in:_:)
kind: method
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# withContiguousMutableStorageIfAvailable(in:_:)

*Instance Method*

Access contents of the buffer if available as contiguous memory block.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
mutating func withContiguousMutableStorageIfAvailable<R>(in range: Range<Int>? = nil, _ body: (UnsafeMutableRawBufferPointer) throws -> sending R) rethrows -> sending R?
```

## Parameters

- `range`: Range of the buffer to access. Pass nil to access the whole buffer.
- `body`: Closure to execute with the memory block

## Discussion

This method calls body(buffer), where buffer is a pointer to the block buffers contiguous storage. If the contiguous storage doesn’t exist,  the method doesn’t call body — it immediately returns nil.
