---
title: "CVImageStereoDisplayMaskRectangle.EdgePoint"
path: /documentation/corevideo/cvimagestereodisplaymaskrectangle/edgepoint
url: https://developer.apple.com/documentation/corevideo/cvimagestereodisplaymaskrectangle/edgepoint
kind: struct
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVImageStereoDisplayMaskRectangle.EdgePoint

*Structure*

Specifies inset point on a vertical edge of the rectangle.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct EdgePoint
```

## Topics

### Initializers

- [`init(x:y:)`](edgepoint/init(x_y_)~0b9e13.md)

### Instance Properties

- [`x`](edgepoint/x.md) — Offset from left edge (0) towards the right edge (width).
- [`y`](edgepoint/y.md) — Offset from top edge (0) towards the bottom edge (height).

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
