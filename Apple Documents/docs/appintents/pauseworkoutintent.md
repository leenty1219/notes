---
title: "PauseWorkoutIntent"
path: /documentation/appintents/pauseworkoutintent
url: https://developer.apple.com/documentation/appintents/pauseworkoutintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# PauseWorkoutIntent

*Protocol*

An App Intent that lets someone pause your app’s current workout session.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
protocol PauseWorkoutIntent : SystemIntent
```

## Mentioned in

- [Responding to the Action button on Apple Watch Ultra](actionbuttonarticle.md)

## Overview

On Apple Watch Ultra, someone can pause your workout by simultaneously pressing the Action button and the side button while your app is running a workout session.

To implement the pause action, create a structure that adopts the `PauseWorkoutIntent` protocol.

```swift
struct MyPauseWorkoutIntent: PauseWorkoutIntent {
   static var title: LocalizedStringResource = "Pause Workout"

   func perform() async throws -> some IntentResult {
       logger.debug("*** Performing a pause intent. ***")
       await MyWorkoutManager.shared.pauseWorkout()
       return .result()
   }
}
```

This intent needs a [`title`](appintent/title.md) property that provides a localized description of the action, and a [`perform()`](appintent/perform().md) method, which the system calls when it triggers the intent.

For more information, see [Responding to the Action button on Apple Watch Ultra](actionbuttonarticle.md).

## Relationships

### Inherits From

- [`AppIntent`](appintent.md) — An interface you use to express app-specific actions and make them available to the rest of the system.
- [`PersistentlyIdentifiable`](persistentlyidentifiable.md) — Defines a string that uniquely identifies a type. This is useful for maintaining the identity of a type, even when its type name is changed.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SystemIntent`](systemintent.md) — Designates intent types provided by App Intents.

## See Also

### Workout support

- [`StartWorkoutIntent`](startworkoutintent.md) — An App Intent for starting a workout.
- [`ResumeWorkoutIntent`](resumeworkoutintent.md) — An App Intent that lets someone resume your app’s paused workout session.
