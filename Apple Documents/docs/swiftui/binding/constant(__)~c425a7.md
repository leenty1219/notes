---
title: "constant(_:)"
path: /documentation/swiftui/binding/constant(_:)
url: https://developer.apple.com/documentation/swiftui/binding/constant(_:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# constant(_:)

*Type Method*

Creates a binding with an immutable value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func constant(_ value: Value) -> Binding<Value>
```

## Parameters

- `value`: An immutable value.

## Discussion

Use this method to create a binding to a value that cannot change. This can be useful when using a [`PreviewProvider`](../previewprovider.md) to see how a view represents different values.

```swift
// Example of binding to an immutable value.
PlayButton(isPlaying: Binding.constant(true))
```

## See Also

### Creating a binding

- [`init(_:)`](init(__)~00a2b9.md) — Creates a binding by projecting the base value to a hashable value.
- [`init(projectedValue:)`](init(projectedvalue_)~68c104.md) — Creates a binding from the value of another binding.
- [`init(get:set:)`](init(get_set_)~9582e8.md) — Creates a binding with closures that read and write the binding value.
