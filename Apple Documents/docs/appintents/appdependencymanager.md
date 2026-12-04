---
title: "AppDependencyManager"
path: /documentation/appintents/appdependencymanager
url: https://developer.apple.com/documentation/appintents/appdependencymanager
kind: class
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# AppDependencyManager

*Class*

An object that manages the registration and initialization of an app intent’s dependencies.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
final class AppDependencyManager
```

## Mentioned in

- [Creating your first app intent](creating-your-first-app-intent.md)
- [Responding to the Action button on Apple Watch Ultra](actionbuttonarticle.md)

## Topics

### Initializers

- [`init()`](appdependencymanager/init().md) — Can be used to initialize a standalone `AppDependencyManager` for dependency injection during testing.

### Instance Methods

- [`add(key:dependency:)`](appdependencymanager/add(key_dependency_)-1hqkg~5835ac.md)
- [`add(key:dependency:)`](appdependencymanager/add(key_dependency_)-2le3x~66dbdf.md)
- [`add(key:dependency:)`](appdependencymanager/add(key_dependency_)-gth5~d716ad.md)

### Type Properties

- [`shared`](appdependencymanager/shared.md)

### Enumerations

- [`AppDependencyManager.Error`](appdependencymanager/error.md)

## See Also

### Dependency management

- [`AppDependency`](appdependency.md) — A property wrapper that resolves a registered dependency at runtime.
