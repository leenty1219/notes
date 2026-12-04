---
title: "DeleteIntent"
path: /documentation/appintents/deleteintent
url: https://developer.apple.com/documentation/appintents/deleteintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# DeleteIntent

*Protocol*

Delete the associated entity(s).

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol DeleteIntent : SystemIntent
```

## Topics

### Associated Types

- [`Entity`](deleteintent/entity.md)

### Instance Properties

- [`entities`](deleteintent/entities.md)

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.

## See Also

### Common actions

- [`OpenIntent`](openintent.md) — An app intent that opens and displays a specific item in your app’s interface.
- [`OpenURLIntent`](openurlintent.md) — An app intent that opens one of your universal links and displays its contents.
- [`SetValueIntent`](setvalueintent.md) — An intent that contains a value which can be set.
- [`DeprecatedAppIntent`](deprecatedappintent.md) — An app intent that marks an action as deprecated and informs people which action to use instead.
