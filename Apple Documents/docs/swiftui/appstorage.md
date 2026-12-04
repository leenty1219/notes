---
title: "AppStorage"
path: /documentation/swiftui/appstorage
url: https://developer.apple.com/documentation/swiftui/appstorage
kind: struct
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# AppStorage

*Structure*

A property wrapper type that reflects a value from `UserDefaults` and invalidates a view on a change in value in that user default.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
@frozen @propertyWrapper struct AppStorage<Value>
```

## Topics

### Storing a value

- [`init(wrappedValue:_:store:)`](appstorage/init(wrappedvalue___store_)~fe44a2.md) — Creates a property that can save and restore tab sidebar customizations.
- [`init(_:store:)`](appstorage/init(__store_)~867006.md) — Creates a property that can read and write an Optional boolean user default.

### Getting the value

- [`wrappedValue`](appstorage/wrappedvalue.md)
- [`projectedValue`](appstorage/projectedvalue.md)

## Relationships

### Conforms To

- [`DynamicProperty`](dynamicproperty.md) — An interface for a stored variable that updates an external property of a view.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Saving state across app launches

- [Restoring your app’s state with SwiftUI](restoring-your-app-s-state-with-swiftui.md) — Provide app continuity for users by preserving their current activities.
- [`defaultAppStorage(_:)`](view/defaultappstorage(__)~566631.md) — The default store used by `AppStorage` contained within the view.
- [`SceneStorage`](scenestorage.md) — A property wrapper type that reads and writes to persisted, per-scene storage.
