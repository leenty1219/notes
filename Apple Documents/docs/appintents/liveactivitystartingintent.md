---
title: "LiveActivityStartingIntent"
path: /documentation/appintents/liveactivitystartingintent
url: https://developer.apple.com/documentation/appintents/liveactivitystartingintent
kind: protocol
module: App Intents
platforms: "iOS 16.1+ (deprecated 17.0), iPadOS 16.1+ (deprecated 17.0), Mac Catalyst 16.1+ (deprecated 17.0), visionOS"
---

# LiveActivityStartingIntent

*Protocol*

An intent that starts, pauses, or otherwise modifies a Live Activity.

**Availability:** iOS 16.1+ (deprecated 17.0), iPadOS 16.1+ (deprecated 17.0), Mac Catalyst 16.1+ (deprecated 17.0), visionOS

```swift
protocol LiveActivityStartingIntent : SystemIntent
```

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.

## See Also

### Deprecated types

- [`AudioStartingIntent`](audiostartingintent.md) — An App Intent that plays, pauses, or otherwise modifies audio playback state when it executes. *(deprecated)*
- [`ForegroundContinuableIntent`](foregroundcontinuableintent.md) — A protocol you use for app intents which begin their work with the app in the background but may request to continue in the foreground. *(deprecated)*
