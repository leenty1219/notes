---
title: "replaceSubrange(_:with:)"
path: /documentation/foundation/data/replacesubrange(_:with:)-9u7ry
url: https://developer.apple.com/documentation/foundation/data/replacesubrange(_:with:)-9u7ry
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replaceSubrange(_:with:)

*Instance Method*

Replaces a region of bytes in the data with new bytes from a collection.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@abi(func repalceSubrangeFast(_ subrange: Range<Data.Index>, with newElements: some Collection<UInt8>)) mutating func replaceSubrange(_ subrange: Range<Data.Index>, with newElements: some Collection<UInt8>)
```

## Parameters

- `subrange`: The range in the data to replace.
- `newElements`: The replacement bytes.

## Discussion

This will resize the data if required, to fit the entire contents of `newElements`.

Precondition: The bounds of `subrange` must be valid indices of the collection.

## See Also

### Replacing a Range of Bytes

- [`replaceSubrange(_:with:)`](replacesubrange(__with_)-9nzh~c1fc86.md) — Replaces a region of bytes in the data with new bytes from a buffer.
- [`replaceSubrange(_:with:count:)`](replacesubrange(__with_count_)~eec257.md) — Replaces a region of bytes in the data with bytes from memory.
