---
title: "init(_:)"
path: /documentation/swiftui/binding/init(_:)
url: https://developer.apple.com/documentation/swiftui/binding/init(_:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:)

*Initializer*

Creates a binding by projecting the base value to a hashable value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init<V>(_ base: Binding<V>) where Value == AnyHashable, V : Hashable
```

## Parameters

- `base`: A `Hashable` value to project to an `AnyHashable` value.

## See Also

### Creating a binding

- [`init(projectedValue:)`](init(projectedvalue_)~68c104.md) — Creates a binding from the value of another binding.
- [`init(get:set:)`](init(get_set_)~9582e8.md) — Creates a binding with closures that read and write the binding value.
- [`constant(_:)`](constant(__)~c425a7.md) — Creates a binding with an immutable value.
