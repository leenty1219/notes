---
title: "HKMetadataKeyCrossTrainerDistance"
path: /documentation/healthkit/hkmetadatakeycrosstrainerdistance
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeycrosstrainerdistance
kind: var
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# HKMetadataKeyCrossTrainerDistance

*Global Variable*

The workout distance displayed by a connected GymKit cross-trainer machine.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
let HKMetadataKeyCrossTrainerDistance: String
```

## Discussion

Set this key on a workout sample representing exercise on a GymKit cross-trainer machine (such as an elliptical cross-trainer). Set its value to an [`HKQuantity`](hkquantity.md) object with a length unit.

## See Also

### GymKit Fitness Equipment

- [`HKMetadataKeyFitnessMachineDuration`](hkmetadatakeyfitnessmachineduration.md) — The workout duration displayed by a connected GymKit fitness machine.
- [`HKMetadataKeyIndoorBikeDistance`](hkmetadatakeyindoorbikedistance.md) — The workout distance displayed by a connected GymKit exercise bike.
