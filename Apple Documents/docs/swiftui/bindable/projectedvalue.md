---
title: "projectedValue"
path: /documentation/swiftui/bindable/projectedvalue
url: https://developer.apple.com/documentation/swiftui/bindable/projectedvalue
kind: property
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# projectedValue

*Instance Property*

The bindable wrapper for the object that creates bindings to its properties using dynamic member lookup.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
var projectedValue: Bindable<Value> { get }
```

## See Also

### Getting the value

- [`wrappedValue`](wrappedvalue.md) — The wrapped object.
- [`subscript(dynamicMember:)`](subscript(dynamicmember_)~d46c0c.md) — Returns a binding to the value of a given key path.
