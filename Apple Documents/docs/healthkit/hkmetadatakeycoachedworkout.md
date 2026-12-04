---
title: "HKMetadataKeyCoachedWorkout"
path: /documentation/healthkit/hkmetadatakeycoachedworkout
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeycoachedworkout
kind: var
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKMetadataKeyCoachedWorkout

*Global Variable*

A key that indicates whether the workout was performed with a coach or personal trainer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
let HKMetadataKeyCoachedWorkout: String
```

## Discussion

Set this key’s value to [`true`](../swift/true.md) if the workout was performed with a coach or personal trainer; otherwise, set it to [`false`](../swift/false.md).

## See Also

### Workout Type

- [`HKMetadataKeyActivityType`](hkmetadatakeyactivitytype.md)
- [`HKMetadataKeyAppleFitnessPlusSession`](hkmetadatakeyapplefitnessplussession.md)
- [`HKMetadataKeyGroupFitness`](hkmetadatakeygroupfitness.md) — A key that indicates whether the workout was performed as part of a group fitness class.
- [`HKMetadataKeyIndoorWorkout`](hkmetadatakeyindoorworkout.md) — A key that indicates whether the workout was performed indoors.
- [`HKMetadataKeyWorkoutBrandName`](hkmetadatakeyworkoutbrandname.md) — The brand name of a particular workout.
