---
title: "AudioStartingIntent"
path: /documentation/appintents/audiostartingintent
url: https://developer.apple.com/documentation/appintents/audiostartingintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+ (deprecated 17.0), iPadOS 16.0+ (deprecated 17.0), Mac Catalyst 16.0+ (deprecated 17.0), macOS 13.0+ (deprecated 14.0), tvOS 16.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 9.0+ (deprecated 10.0)"
---

# AudioStartingIntent

*Protocol*

An App Intent that plays, pauses, or otherwise modifies audio playback state when it executes.

**Availability:** iOS 16.0+ (deprecated 17.0), iPadOS 16.0+ (deprecated 17.0), Mac Catalyst 16.0+ (deprecated 17.0), macOS 13.0+ (deprecated 14.0), tvOS 16.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 9.0+ (deprecated 10.0)

```swift
protocol AudioStartingIntent : SystemIntent
```

## Overview

Adopt this protocol to indicate to the system that your App Intent plays audio. The system can then avoid dialogue or other experiences that might interrupt that audio.

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.

## See Also

### Deprecated types

- [`ForegroundContinuableIntent`](foregroundcontinuableintent.md) — A protocol you use for app intents which begin their work with the app in the background but may request to continue in the foreground. *(deprecated)*
- [`LiveActivityStartingIntent`](liveactivitystartingintent.md) — An intent that starts, pauses, or otherwise modifies a Live Activity. *(deprecated)*
