---
title: "HKMetadataKeyIndoorBikeDistance"
path: /documentation/healthkit/hkmetadatakeyindoorbikedistance
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyindoorbikedistance
kind: var
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# HKMetadataKeyIndoorBikeDistance

*Global Variable*

The workout distance displayed by a connected GymKit exercise bike.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
let HKMetadataKeyIndoorBikeDistance: String
```

## Discussion

Set this key on a workout sample representing exercise on a GymKit exercise bike. Set its value to an [`HKQuantity`](hkquantity.md) object with a length unit.

## See Also

### GymKit Fitness Equipment

- [`HKMetadataKeyFitnessMachineDuration`](hkmetadatakeyfitnessmachineduration.md) — The workout duration displayed by a connected GymKit fitness machine.
- [`HKMetadataKeyCrossTrainerDistance`](hkmetadatakeycrosstrainerdistance.md) — The workout distance displayed by a connected GymKit cross-trainer machine.
