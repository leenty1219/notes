---
title: "enumerateBytes(_:)"
path: /documentation/foundation/data/enumeratebytes(_:)
url: https://developer.apple.com/documentation/foundation/data/enumeratebytes(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+, Swift (deprecated 5.0)"
---

# enumerateBytes(_:)

*Instance Method*

Enumerates the contents of the data’s buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+, Swift (deprecated 5.0)

```swift
func enumerateBytes(_ block: (UnsafeBufferPointer<UInt8>, Data.Index, inout Bool) -> Void)
```

## Parameters

- `block`: The closure to invoke for each region of data. You may stop the enumeration by setting the `stop` parameter to `true`.

## Discussion

In some cases, (for example, a [`Data`](../data.md) backed by a `dispatch_data_t`, the bytes may be stored discontiguously. In those cases, this function invokes the closure for each contiguous region of bytes.

## See Also

### Iterating Over Bytes

- [`makeIterator()`](makeiterator().md) — Returns an iterator over the contents of the data.
- [`Data.Iterator`](iterator.md) — An iterator that operates over the contents of data.
