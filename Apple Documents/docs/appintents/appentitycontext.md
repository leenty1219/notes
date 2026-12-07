---
title: "AppEntityContext"
path: /documentation/appintents/appentitycontext
url: https://developer.apple.com/documentation/appintents/appentitycontext
kind: struct
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AppEntityContext

*Structure*

The context used to scope suggested entity donations to a specific domain.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct AppEntityContext
```

## Overview

Pass a `AppEntityContext` when donating or removing entities via [`RelevantEntities`](relevantentities.md) to associate suggestions with the appropriate part of the app experience.

Use extensions defined by framework overlays (such as the HealthKit overlay) to create context values for specific domains.

## Topics

### Type Methods

- [`audio(_:)`](appentitycontext/audio(__)~a604f5.md) — An audio-related context.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Entity relevance

- [`RelevantEntities`](relevantentities.md) — A type you use to donate your app’s songs, albums, artists, and other media items to play during workouts.
- [`AudioContext`](audiocontext.md) — Specifies the type of audio activity to associate with a suggested entity, allowing the system to surface relevant suggestions at the right moment.
