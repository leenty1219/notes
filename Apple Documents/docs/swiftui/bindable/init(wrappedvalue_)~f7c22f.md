---
title: "init(wrappedValue:)"
path: /documentation/swiftui/bindable/init(wrappedvalue:)
url: https://developer.apple.com/documentation/swiftui/bindable/init(wrappedvalue:)
kind: init
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(wrappedValue:)

*Initializer*

Creates a bindable object from an observable object.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init(wrappedValue: Value)
```

## Discussion

You should not call this initializer directly. Instead, declare a property with the `@Bindable` attribute, and provide an initial value.

## See Also

### Creating a bindable value

- [`init(_:)`](init(__)~00a2b9.md) — Creates a bindable object from an observable object.
- [`init(projectedValue:)`](init(projectedvalue_)~68c104.md) — Creates a bindable from the value of another bindable.
