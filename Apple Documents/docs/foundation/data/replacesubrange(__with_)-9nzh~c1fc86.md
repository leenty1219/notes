---
title: "replaceSubrange(_:with:)"
path: /documentation/foundation/data/replacesubrange(_:with:)-9nzh
url: https://developer.apple.com/documentation/foundation/data/replacesubrange(_:with:)-9nzh
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replaceSubrange(_:with:)

*Instance Method*

Replaces a region of bytes in the data with new bytes from a buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func replaceSubrange<SourceType>(_ subrange: Range<Data.Index>, with buffer: UnsafeBufferPointer<SourceType>)
```

## Parameters

- `subrange`: The range in the data to replace.
- `buffer`: The replacement bytes.

## Discussion

This will resize the data if required, to fit the entire contents of `buffer`.

Precondition: The bounds of `subrange` must be valid indices of the collection.

## See Also

### Replacing a Range of Bytes

- [`replaceSubrange(_:with:)`](replacesubrange(__with_)-9u7ry~f5701d.md) — Replaces a region of bytes in the data with new bytes from a collection.
- [`replaceSubrange(_:with:count:)`](replacesubrange(__with_count_)~eec257.md) — Replaces a region of bytes in the data with bytes from memory.
