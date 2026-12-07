---
title: "AppDependencyManager.Error"
path: /documentation/appintents/appdependencymanager/error
url: https://developer.apple.com/documentation/appintents/appdependencymanager/error
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# AppDependencyManager.Error

*Enumeration*

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
enum Error<Value>
```

## Topics

### Enumeration Cases

- [`AppDependencyManager.Error.failedToLoadDependency(_:_:)`](error/failedtoloaddependency(____)~496646.md)
- [`AppDependencyManager.Error.failedToRetrieveDependency(_:_:)`](error/failedtoretrievedependency(____)~ea700f.md)
- [`AppDependencyManager.Error.incorrectDependencyType(_:_:_:)`](error/incorrectdependencytype(______)~2f71c9.md)

## Relationships

### Conforms To

- [`Error`](../../swift/error.md) — A type representing an error value that can be thrown.
- [`LocalizedError`](../../foundation/localizederror.md) — A specialized error that provides localized messages describing the error and why it occurred.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
