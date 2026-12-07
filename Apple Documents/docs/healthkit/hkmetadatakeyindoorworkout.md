---
title: "HKMetadataKeyIndoorWorkout"
path: /documentation/healthkit/hkmetadatakeyindoorworkout
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyindoorworkout
kind: var
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKMetadataKeyIndoorWorkout

*Global Variable*

A key that indicates whether the workout was performed indoors.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
let HKMetadataKeyIndoorWorkout: String
```

## Discussion

Set this key’s value to [`true`](../swift/true.md) if the workout was performed indoors; otherwise, set it to [`false`](../swift/false.md).

## See Also

### Workout Type

- [`HKMetadataKeyActivityType`](hkmetadatakeyactivitytype.md)
- [`HKMetadataKeyAppleFitnessPlusSession`](hkmetadatakeyapplefitnessplussession.md)
- [`HKMetadataKeyCoachedWorkout`](hkmetadatakeycoachedworkout.md) — A key that indicates whether the workout was performed with a coach or personal trainer.
- [`HKMetadataKeyGroupFitness`](hkmetadatakeygroupfitness.md) — A key that indicates whether the workout was performed as part of a group fitness class.
- [`HKMetadataKeyWorkoutBrandName`](hkmetadatakeyworkoutbrandname.md) — The brand name of a particular workout.
