---
title: "ExclusiveGesture.Value"
path: /documentation/swiftui/exclusivegesture/value
url: https://developer.apple.com/documentation/swiftui/exclusivegesture/value
kind: enum
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ExclusiveGesture.Value

*Enumeration*

The value of an exclusive gesture that indicates which of two gestures succeeded.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen enum Value
```

## Topics

### Getting gesture values

- [`ExclusiveGesture.Value.first(_:)`](value/first(__)~876b5a.md) — The first of two gestures succeeded.
- [`ExclusiveGesture.Value.second(_:)`](value/second(__)~079b20.md) — The second of two gestures succeeded.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
