---
title: "append(_:count:)"
path: /documentation/foundation/data/append(_:count:)
url: https://developer.apple.com/documentation/foundation/data/append(_:count:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# append(_:count:)

*Instance Method*

Appends the specified bytes from memory to the end of the data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func append(_ bytes: UnsafePointer<UInt8>, count: Int)
```

## See Also

### Adding Bytes

- [`append(_:)`](append(__)-vjwy~fd696d.md) — Appends the specified data to the end of this data.
- [`append(_:)`](append(__)-xtlw~9a68f0.md) — Append a buffer of bytes to the data.
- [`reserveCapacity(_:)`](reservecapacity(__)~7f4a4e.md) — Prepares the collection to store the specified number of elements, when doing so is appropriate for the underlying type.
