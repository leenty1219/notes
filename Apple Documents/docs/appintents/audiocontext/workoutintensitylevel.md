---
title: "AudioContext.WorkoutIntensityLevel"
path: /documentation/appintents/audiocontext/workoutintensitylevel
url: https://developer.apple.com/documentation/appintents/audiocontext/workoutintensitylevel
kind: struct
module: AppIntents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AudioContext.WorkoutIntensityLevel

*Structure*

The intensity level of a workout session.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct WorkoutIntensityLevel
```

## Overview

Use this type to specify a workout intensity level when donating entities for workout contexts. You can also initialize it with an `HKWorkoutActivityType` to donate entities for a specific workout type.

## Topics

### Initializers

- [`init(_:)`](workoutintensitylevel/init(__)~00a2b9.md) — Creates an intensity level from an `HKWorkoutActivityType`.
- [`init(rawValue:)`](workoutintensitylevel/init(rawvalue_)~856649.md)

### Instance Properties

- [`rawValue`](workoutintensitylevel/rawvalue.md)

### Type Properties

- [`high`](workoutintensitylevel/high.md) — A high-intensity workout such as running, HIIT, or cross-training.
- [`low`](workoutintensitylevel/low.md) — A low-intensity workout such as yoga, stretching, or walking.
- [`medium`](workoutintensitylevel/medium.md) — A medium-intensity workout such as cycling, hiking, or swimming.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
