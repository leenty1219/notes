---
title: "init(rect:)"
path: /documentation/foundation/nsvalue/init(rect:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(rect:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(rect:)

*Initializer*

Creates a new value object containing the specified Foundation rectangle structure.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(rect: NSRect)
```

## Parameters

- `rect`: The value for the new object.

## Return Value

A new value object that contains the data in the `rect` structure.

## See Also

### Related Documentation

- [`NSRect`](../nsrect.md) — A rectangle.

### Working with Foundation Geometry Values

- [`init(point:)`](init(point_)~672769.md) — Creates a new value object containing the specified Foundation point structure.
- [`init(size:)`](init(size_)~7fc923.md) — Creates a new value object containing the specified Foundation size structure.
- [`pointValue`](pointvalue.md) — The Foundation point structure representation of the value.
- [`sizeValue`](sizevalue.md) — The Foundation size structure representation of the value.
- [`rectValue`](rectvalue.md) — The Foundation rectangle structure representation of the value.
