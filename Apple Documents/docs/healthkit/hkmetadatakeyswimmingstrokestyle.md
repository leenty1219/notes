---
title: "HKMetadataKeySwimmingStrokeStyle"
path: /documentation/healthkit/hkmetadatakeyswimmingstrokestyle
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyswimmingstrokestyle
kind: var
module: HealthKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+"
---

# HKMetadataKeySwimmingStrokeStyle

*Global Variable*

A key that indicates the predominant stroke style for a lap of swimming.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 3.0+

```swift
let HKMetadataKeySwimmingStrokeStyle: String
```

## Discussion

Set this key on workout lap events. Set its value to an [`NSNumber`](../foundation/nsnumber.md) object that contains a valid value from the  [`HKSwimmingStrokeStyle`](hkswimmingstrokestyle.md) enumeration.

## Topics

### Valid Stroke Styles

- [`HKSwimmingStrokeStyle`](hkswimmingstrokestyle.md) — The style of stroke while swimming.

## See Also

### Swimming

- [`HKMetadataKeySwimmingLocationType`](hkmetadatakeyswimminglocationtype.md) — A key that indicates the location for a swimming workout.
- [`HKMetadataKeyLapLength`](hkmetadatakeylaplength.md) — A key that indicates the length of a lap during a workout.
- [`HKMetadataKeySWOLFScore`](hkmetadatakeyswolfscore.md)
- [`HKMetadataKeyWaterSalinity`](hkmetadatakeywatersalinity.md)
