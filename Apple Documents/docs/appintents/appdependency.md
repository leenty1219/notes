---
title: "AppDependency"
path: /documentation/appintents/appdependency
url: https://developer.apple.com/documentation/appintents/appdependency
kind: class
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# AppDependency

*Class*

A property wrapper that resolves a registered dependency at runtime.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
@propertyWrapper final class AppDependency<Value> where Value : Sendable
```

## Mentioned in

- [Responding to the Action button on Apple Watch Ultra](actionbuttonarticle.md)
- [Displaying static and interactive snippets](displaying-static-and-interactive-snippets.md)

## Topics

### Initializers

- [`init(key:manager:)`](appdependency/init(key_manager_)~00032e.md)
- [`init(key:manager:default:)`](appdependency/init(key_manager_default_)-226je~de03dd.md)
- [`init(key:manager:default:)`](appdependency/init(key_manager_default_)-wvhz~384731.md)

### Instance Properties

- [`projectedValue`](appdependency/projectedvalue.md)
- [`wrappedValue`](appdependency/wrappedvalue.md)

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Dependency management

- [`AppDependencyManager`](appdependencymanager.md) — An object that manages the registration and initialization of an app intent’s dependencies.
