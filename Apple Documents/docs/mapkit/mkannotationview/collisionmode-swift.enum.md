---
title: "MKAnnotationView.CollisionMode"
path: /documentation/mapkit/mkannotationview/collisionmode-swift.enum
url: https://developer.apple.com/documentation/mapkit/mkannotationview/collisionmode-swift.enum
kind: enum
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# MKAnnotationView.CollisionMode

*Enumeration*

Constants that indicates how to interpret the collision frame rectangle of an annotation view.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
enum CollisionMode
```

## Topics

### Enumeration Cases

- [`MKAnnotationView.CollisionMode.rectangle`](collisionmode-swift.enum/rectangle.md) — A constant that indicates that the annotation view uses the full collision frame rectangle for detecting collisions.
- [`MKAnnotationView.CollisionMode.circle`](collisionmode-swift.enum/circle.md) — A constant that indicates that the annotation view uses an inscribed circle in the collision frame rectangle to determine collisions.
- [`MKAnnotationView.CollisionMode.none`](collisionmode-swift.enum/none.md) — A constant indicating that collisions can’t occur.
- [`MKAnnotationView.CollisionMode.rectangle`](collisionmode-swift.enum/rectangle.md) — A constant that indicates that the annotation view uses the full collision frame rectangle for detecting collisions.
- [`MKAnnotationView.CollisionMode.circle`](collisionmode-swift.enum/circle.md) — A constant that indicates that the annotation view uses an inscribed circle in the collision frame rectangle to determine collisions.
- [`MKAnnotationView.CollisionMode.none`](collisionmode-swift.enum/none.md) — A constant indicating that collisions can’t occur.

### Initializers

- [`init(rawValue:)`](collisionmode-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing collisions between annotation views

- [`collisionMode`](collisionmode-swift.property.md) — The collision mode to use when interpreting the collision frame rectangle.
