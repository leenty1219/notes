---
title: "Chirality"
path: /documentation/swiftui/chirality
url: https://developer.apple.com/documentation/swiftui/chirality
kind: enum
module: SwiftUI
platforms: "macOS 26.0+, visionOS 2.0+"
---

# Chirality

*Enumeration*

The chirality, or handedness, of a pose.

**Availability:** macOS 26.0+, visionOS 2.0+

```swift
@frozen enum Chirality
```

## Topics

### Enumeration Cases

- [`Chirality.left`](chirality/left.md) — Indicates a left-handed pose.
- [`Chirality.right`](chirality/right.md) — Indicates a right-handed pose.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Recognizing spatial events

- [`SpatialEventGesture`](spatialeventgesture.md) — A gesture that provides information about ongoing spatial events like clicks and touches.
- [`SpatialEventCollection`](spatialeventcollection.md) — A collection of spatial input events that target a specific view.
