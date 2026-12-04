---
title: "SetFocusFilterIntentError"
path: /documentation/appintents/setfocusfilterintenterror
url: https://developer.apple.com/documentation/appintents/setfocusfilterintenterror
kind: enum
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# SetFocusFilterIntentError

*Enumeration*

Errors that can occur when you try to retrieve the current Focus configuration settings.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
enum SetFocusFilterIntentError
```

## Topics

### Getting the error codes

- [`SetFocusFilterIntentError.missingParameterValue`](setfocusfilterintenterror/missingparametervalue.md) — An error indicating that the intent has an invalid parameter value.
- [`SetFocusFilterIntentError.notFound`](setfocusfilterintenterror/notfound.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`LocalizedError`](../foundation/localizederror.md) — A specialized error that provides localized messages describing the error and why it occurred.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
