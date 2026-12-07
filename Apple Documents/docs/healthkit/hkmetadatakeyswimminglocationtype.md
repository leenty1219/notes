---
title: "HKMetadataKeySwimmingLocationType"
path: /documentation/healthkit/hkmetadatakeyswimminglocationtype
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyswimminglocationtype
kind: var
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# HKMetadataKeySwimmingLocationType

*Global Variable*

A key that indicates the location for a swimming workout.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
let HKMetadataKeySwimmingLocationType: String
```

## Discussion

Set this key on a workout object that represents swimming. Set its value to an [`NSNumber`](../foundation/nsnumber.md) object that contains a valid value from the [`HKWorkoutSwimmingLocationType`](hkworkoutswimminglocationtype.md) enumeration.

## Topics

### Valid Swimming Locations

- [`HKWorkoutSwimmingLocationType`](hkworkoutswimminglocationtype.md) — The possible locations for swimming.

## See Also

### Swimming

- [`HKMetadataKeySwimmingStrokeStyle`](hkmetadatakeyswimmingstrokestyle.md) — A key that indicates the predominant stroke style for a lap of swimming.
- [`HKMetadataKeyLapLength`](hkmetadatakeylaplength.md) — A key that indicates the length of a lap during a workout.
- [`HKMetadataKeySWOLFScore`](hkmetadatakeyswolfscore.md)
- [`HKMetadataKeyWaterSalinity`](hkmetadatakeywatersalinity.md)
