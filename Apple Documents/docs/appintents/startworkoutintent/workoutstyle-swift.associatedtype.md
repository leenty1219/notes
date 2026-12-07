---
title: "WorkoutStyle"
path: /documentation/appintents/startworkoutintent/workoutstyle-swift.associatedtype
url: https://developer.apple.com/documentation/appintents/startworkoutintent/workoutstyle-swift.associatedtype
kind: associatedtype
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# WorkoutStyle

*Associated Type*

The type to use for defining the intent’s workout style.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
associatedtype WorkoutStyle : AppValue
```

## Discussion

Assign a type that adopts either the [`AppEnum`](../appenum.md) or [`AppEntity`](../appentity.md) protocol.

## See Also

### Defining supported workouts

- [`workoutStyle`](workoutstyle-swift.property.md) — The workout style for the intent.
- [`suggestedWorkouts`](suggestedworkouts.md) — A list of the supported workout styles.
- [`invalidateSuggestedWorkouts()`](invalidatesuggestedworkouts().md) — Tells the system when the list of suggested workouts changes.
