---
title: "projectedValue"
path: /documentation/swiftui/focusedbinding/projectedvalue
url: https://developer.apple.com/documentation/swiftui/focusedbinding/projectedvalue
kind: property
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# projectedValue

*Instance Property*

A binding to the optional value.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
var projectedValue: Binding<Value?> { get }
```

## Discussion

The unwrapped value is `nil` when no focused view hierarchy has published a corresponding binding.

## See Also

### Getting the value

- [`wrappedValue`](wrappedvalue.md) — The unwrapped value for the focus key given the current scope and state of the focused view hierarchy.
