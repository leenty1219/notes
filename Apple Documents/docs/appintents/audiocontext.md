---
title: "AudioContext"
path: /documentation/appintents/audiocontext
url: https://developer.apple.com/documentation/appintents/audiocontext
kind: struct
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AudioContext

*Structure*

Specifies the type of audio activity to associate with a suggested entity, allowing the system to surface relevant suggestions at the right moment.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct AudioContext
```

## Topics

### Structures

- [`AudioContext.WorkoutIntensityLevel`](audiocontext/workoutintensitylevel.md) — The intensity level of a workout session.

### Type Properties

- [`nowPlaying`](audiocontext/nowplaying.md) — The Now Playing control or complication.
- [`workout`](audiocontext/workout.md) — A workout session of any type.

### Type Methods

- [`workout(activityType:)`](audiocontext/workout(activitytype_)~e5de8f.md) — A workout session of the given activity type.
- [`workout(intensityLevel:)`](audiocontext/workout(intensitylevel_)~8abf2b.md) — A workout session of the given intensity level.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Entity relevance

- [`RelevantEntities`](relevantentities.md) — A type you use to donate your app’s songs, albums, artists, and other media items to play during workouts.
- [`AppEntityContext`](appentitycontext.md) — The context used to scope suggested entity donations to a specific domain.
