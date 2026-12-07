---
title: "NSRectEdge"
path: /documentation/foundation/nsrectedge
url: https://developer.apple.com/documentation/foundation/nsrectedge
kind: enum
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSRectEdge

*Enumeration*

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
enum NSRectEdge
```

## Topics

### Minimum and maximum values

- [`NSRectEdge.maxX`](nsrectedge/maxx.md) — The maximum X edge.
- [`NSRectEdge.maxY`](nsrectedge/maxy.md) — The maximum Y edge.
- [`NSRectEdge.minX`](nsrectedge/minx.md) — The minimum X edge.
- [`NSRectEdge.minY`](nsrectedge/miny.md) — The minimum Y edge.

### Initializers

- [`init(rawValue:)`](nsrectedge/init(rawvalue_)~856649.md)
- [`init(rectEdge:)`](nsrectedge/init(rectedge_)~f515e5.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Related Types

- [`AlignmentOptions`](alignmentoptions.md) — Values representing alignment operations.
- [`NSRectArray`](nsrectarray.md) — Type indicating a parameter is array of `NSRect` structures.
- [`NSRectPointer`](nsrectpointer.md) — Type indicating a parameter is a pointer to an `NSRect` structure.
