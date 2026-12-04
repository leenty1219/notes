---
title: "HKMetadataKeyElevationDescended"
path: /documentation/healthkit/hkmetadatakeyelevationdescended
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyelevationdescended
kind: var
module: HealthKit
platforms: "iOS 11.2+, iPadOS 11.2+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.2+"
---

# HKMetadataKeyElevationDescended

*Global Variable*

A key that indicates the cumulative elevation descended during a workout.

**Availability:** iOS 11.2+, iPadOS 11.2+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.2+

```swift
let HKMetadataKeyElevationDescended: String
```

## Mentioned in

- [Receiving Downhill Skiing and Snowboarding Data](receiving-downhill-skiing-and-snowboarding-data.md)

## Discussion

Set this key on  a workout, workout segment, or a quantity sample that represents distance. Set its value to an [`HKQuantity`](hkquantity.md) object with a length unit.

HealthKit assigns this metadata key to the segments it automatically creates for [`HKWorkoutActivityType.downhillSkiing`](hkworkoutactivitytype/downhillskiing.md) and [`HKWorkoutActivityType.snowboarding`](hkworkoutactivitytype/snowboarding.md) workout sessions (Apple Watch Series 3 only).

## See Also

### Skiing and Snowboarding

- [`HKMetadataKeyAlpineSlopeGrade`](hkmetadatakeyalpineslopegrade.md) — A key that indicates the percent slope of a ski run.
- [`HKMetadataKeyElevationAscended`](hkmetadatakeyelevationascended.md) — A key that indicates the cumulative elevation ascended during a workout.
