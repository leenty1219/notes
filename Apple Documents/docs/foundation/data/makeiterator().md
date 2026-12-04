---
title: "makeIterator()"
path: /documentation/foundation/data/makeiterator()
url: https://developer.apple.com/documentation/foundation/data/makeiterator()
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# makeIterator()

*Instance Method*

Returns an iterator over the contents of the data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func makeIterator() -> Data.Iterator
```

## Discussion

The iterator will increment byte-by-byte.

## See Also

### Iterating Over Bytes

- [`Data.Iterator`](iterator.md) — An iterator that operates over the contents of data.
- [`enumerateBytes(_:)`](enumeratebytes(__)~6bc357.md) — Enumerates the contents of the data’s buffer.
