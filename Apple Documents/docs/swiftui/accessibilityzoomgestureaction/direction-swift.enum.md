---
title: "AccessibilityZoomGestureAction.Direction"
path: /documentation/swiftui/accessibilityzoomgestureaction/direction-swift.enum
url: https://developer.apple.com/documentation/swiftui/accessibilityzoomgestureaction/direction-swift.enum
kind: enum
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AccessibilityZoomGestureAction.Direction

*Enumeration*

A direction that matches the movement of a zoom gesture performed by an assistive technology, such as a swipe up and down in Voiceover’s zoom rotor.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@frozen enum Direction
```

## Topics

### Getting the direction

- [`AccessibilityZoomGestureAction.Direction.zoomIn`](direction-swift.enum/zoomin.md) — The gesture direction that represents zooming in.
- [`AccessibilityZoomGestureAction.Direction.zoomOut`](direction-swift.enum/zoomout.md) — The gesture direction that represents zooming out.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the action’s direction

- [`direction`](direction-swift.property.md) — The zoom gesture’s direction.
