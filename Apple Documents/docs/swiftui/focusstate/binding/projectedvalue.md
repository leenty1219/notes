---
title: "projectedValue"
path: /documentation/swiftui/focusstate/binding/projectedvalue
url: https://developer.apple.com/documentation/swiftui/focusstate/binding/projectedvalue
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# projectedValue

*Instance Property*

A projection of the binding value that returns a binding.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var projectedValue: FocusState<Value>.Binding { get }
```

## Discussion

Use the projected value to pass a binding value down a view hierarchy.

## See Also

### Inspecting the binding

- [`wrappedValue`](wrappedvalue.md) — The underlying value referenced by the bound property.
