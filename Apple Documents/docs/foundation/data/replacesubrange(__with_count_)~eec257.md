---
title: "replaceSubrange(_:with:count:)"
path: /documentation/foundation/data/replacesubrange(_:with:count:)
url: https://developer.apple.com/documentation/foundation/data/replacesubrange(_:with:count:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# replaceSubrange(_:with:count:)

*Instance Method*

Replaces a region of bytes in the data with bytes from memory.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func replaceSubrange(_ subrange: Range<Data.Index>, with bytes: UnsafeRawPointer, count cnt: Int)
```

## See Also

### Replacing a Range of Bytes

- [`replaceSubrange(_:with:)`](replacesubrange(__with_)-9u7ry~f5701d.md) — Replaces a region of bytes in the data with new bytes from a collection.
- [`replaceSubrange(_:with:)`](replacesubrange(__with_)-9nzh~c1fc86.md) — Replaces a region of bytes in the data with new bytes from a buffer.
