---
title: "ForegroundContinuableIntent"
path: /documentation/appintents/foregroundcontinuableintent
url: https://developer.apple.com/documentation/appintents/foregroundcontinuableintent
kind: protocol
module: App Intents
platforms: "iOS 16.4+ (deprecated 26.0), iPadOS 16.4+ (deprecated 26.0), Mac Catalyst 16.4+ (deprecated 26.0), macOS 13.3+ (deprecated 26.0), tvOS 16.4+ (deprecated 26.0), visionOS, watchOS 9.4+ (deprecated 26.0)"
---

# ForegroundContinuableIntent

*Protocol*

A protocol you use for app intents which begin their work with the app in the background but may request to continue in the foreground.

**Availability:** iOS 16.4+ (deprecated 26.0), iPadOS 16.4+ (deprecated 26.0), Mac Catalyst 16.4+ (deprecated 26.0), macOS 13.3+ (deprecated 26.0), tvOS 16.4+ (deprecated 26.0), visionOS, watchOS 9.4+ (deprecated 26.0)

```swift
protocol ForegroundContinuableIntent : AppIntent
```

## Overview

This protocol is deprecated, please include `.foreground(.dynamic)` in the [`supportedModes`](appintent/supportedmodes.md) of your app intent instead. For backward compatibility, you can provide conformance to this protocol in an extension, for example:

```swift
@available(*, deprecated)
extension OrderSoupIntent: ForegroundContinuableIntent {}
```

## Topics

### Instance Methods

- [`needsToContinueInForegroundError(_:continuation:)`](foregroundcontinuableintent/needstocontinueinforegrounderror(__continuation_)~4458eb.md) — A method you call to ask a person to continue an intent’s action in the foreground after it encounters an error. *(deprecated)*
- [`requestToContinueInForeground(_:continuation:)`](foregroundcontinuableintent/requesttocontinueinforeground(__continuation_)~4528b9.md) — A method you call to ask a person to continue an action in the foreground. *(deprecated)*

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Deprecated types

- [`AudioStartingIntent`](audiostartingintent.md) — An App Intent that plays, pauses, or otherwise modifies audio playback state when it executes. *(deprecated)*
- [`LiveActivityStartingIntent`](liveactivitystartingintent.md) — An intent that starts, pauses, or otherwise modifies a Live Activity. *(deprecated)*
