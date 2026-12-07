---
title: "FocusedObject.Wrapper"
path: /documentation/swiftui/focusedobject/wrapper
url: https://developer.apple.com/documentation/swiftui/focusedobject/wrapper
kind: struct
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# FocusedObject.Wrapper

*Structure*

A wrapper around the underlying focused object that can create bindings to its properties using dynamic member lookup.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@MainActor @preconcurrency @dynamicMemberLookup @frozen struct Wrapper
```

## Topics

### Accessing members

- [`subscript(dynamicMember:)`](wrapper/subscript(dynamicmember_)~d46c0c.md) — Returns a binding to the value of a given key path.

## See Also

### Getting the value

- [`projectedValue`](projectedvalue.md) — A projection of the focused object that creates bindings to its properties using dynamic member lookup.
- [`wrappedValue`](wrappedvalue.md) — The underlying value referenced by the focused object.
