---
title: "EnvironmentObject.Wrapper"
path: /documentation/swiftui/environmentobject/wrapper
url: https://developer.apple.com/documentation/swiftui/environmentobject/wrapper
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# EnvironmentObject.Wrapper

*Structure*

A wrapper of the underlying environment object that can create bindings to its properties using dynamic member lookup.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@MainActor @dynamicMemberLookup @frozen @preconcurrency struct Wrapper
```

## Topics

### Getting a binding value

- [`subscript(dynamicMember:)`](wrapper/subscript(dynamicmember_)~d46c0c.md) — Returns a binding to the resulting value of a given key path.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the value

- [`wrappedValue`](wrappedvalue.md) — The underlying value referenced by the environment object.
- [`projectedValue`](projectedvalue.md) — A projection of the environment object that creates bindings to its properties using dynamic member lookup.
