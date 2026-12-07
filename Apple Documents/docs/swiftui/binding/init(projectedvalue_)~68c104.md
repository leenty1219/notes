---
title: "init(projectedValue:)"
path: /documentation/swiftui/binding/init(projectedvalue:)
url: https://developer.apple.com/documentation/swiftui/binding/init(projectedvalue:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(projectedValue:)

*Initializer*

Creates a binding from the value of another binding.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@export(implementation) init(projectedValue: Binding<Value>)
```

## See Also

### Creating a binding

- [`init(_:)`](init(__)~00a2b9.md) — Creates a binding by projecting the base value to a hashable value.
- [`init(get:set:)`](init(get_set_)~9582e8.md) — Creates a binding with closures that read and write the binding value.
- [`constant(_:)`](constant(__)~c425a7.md) — Creates a binding with an immutable value.
