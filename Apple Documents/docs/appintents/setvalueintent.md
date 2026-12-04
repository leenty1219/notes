---
title: "SetValueIntent"
path: /documentation/appintents/setvalueintent
url: https://developer.apple.com/documentation/appintents/setvalueintent
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# SetValueIntent

*Protocol*

An intent that contains a value which can be set.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol SetValueIntent<ValueType> : AppIntent
```

## Overview

```swift
struct ToggleSilentMode: SetValueIntent {
   static var title = LocalizedStringResource("Silent Mode")

   @Parameter(title: "Silent")
   var value: Bool
}
```

## Topics

### Associated Types

- [`ValueType`](setvalueintent/valuetype.md)

### Instance Properties

- [`value`](setvalueintent/value.md)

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
- [`DeleteIntent`](deleteintent.md) — Delete the associated entity(s).
- [`DeprecatedAppIntent`](deprecatedappintent.md) — An app intent that marks an action as deprecated and informs people which action to use instead.
