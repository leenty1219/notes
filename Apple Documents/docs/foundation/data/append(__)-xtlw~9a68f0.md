---
title: "append(_:)"
path: /documentation/foundation/data/append(_:)-xtlw
url: https://developer.apple.com/documentation/foundation/data/append(_:)-xtlw
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# append(_:)

*Instance Method*

Append a buffer of bytes to the data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
mutating func append<SourceType>(_ buffer: UnsafeBufferPointer<SourceType>)
```

## Parameters

- `buffer`: The buffer of bytes to append. The size is calculated from `SourceType` and `buffer.count`.

## See Also

### Adding Bytes

- [`append(_:)`](append(__)-vjwy~fd696d.md) — Appends the specified data to the end of this data.
- [`append(_:count:)`](append(__count_)~62f06c.md) — Appends the specified bytes from memory to the end of the data.
- [`reserveCapacity(_:)`](reservecapacity(__)~7f4a4e.md) — Prepares the collection to store the specified number of elements, when doing so is appropriate for the underlying type.
