---
title: "HKMetadataKeyGroupFitness"
path: /documentation/healthkit/hkmetadatakeygroupfitness
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeygroupfitness
kind: var
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKMetadataKeyGroupFitness

*Global Variable*

A key that indicates whether the workout was performed as part of a group fitness class.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
let HKMetadataKeyGroupFitness: String
```

## Discussion

Set this key’s value to [`true`](../swift/true.md) if the workout was part of a group fitness class; otherwise, set it to[`false`](../swift/false.md).

## See Also

### Workout Type

- [`HKMetadataKeyActivityType`](hkmetadatakeyactivitytype.md)
- [`HKMetadataKeyAppleFitnessPlusSession`](hkmetadatakeyapplefitnessplussession.md)
- [`HKMetadataKeyCoachedWorkout`](hkmetadatakeycoachedworkout.md) — A key that indicates whether the workout was performed with a coach or personal trainer.
- [`HKMetadataKeyIndoorWorkout`](hkmetadatakeyindoorworkout.md) — A key that indicates whether the workout was performed indoors.
- [`HKMetadataKeyWorkoutBrandName`](hkmetadatakeyworkoutbrandname.md) — The brand name of a particular workout.
