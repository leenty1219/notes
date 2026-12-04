---
title: "DeprecatedAppIntent"
path: /documentation/appintents/deprecatedappintent
url: https://developer.apple.com/documentation/appintents/deprecatedappintent
kind: protocol
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# DeprecatedAppIntent

*Protocol*

An app intent that marks an action as deprecated and informs people which action to use instead.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
protocol DeprecatedAppIntent : AppIntent
```

## Topics

### Associated Types

- [`ReplacementIntent`](deprecatedappintent/replacementintent.md)

### Type Properties

- [`deprecation`](deprecatedappintent/deprecation.md)

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Common actions

- [`OpenIntent`](openintent.md) — An app intent that opens and displays a specific item in your app’s interface.
- [`OpenURLIntent`](openurlintent.md) — An app intent that opens one of your universal links and displays its contents.
- [`SetValueIntent`](setvalueintent.md) — An intent that contains a value which can be set.
- [`DeleteIntent`](deleteintent.md) — Delete the associated entity(s).
