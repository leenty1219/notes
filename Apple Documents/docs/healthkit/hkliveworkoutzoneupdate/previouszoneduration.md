---
title: "previousZoneDuration"
path: /documentation/healthkit/hkliveworkoutzoneupdate/previouszoneduration
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutzoneupdate/previouszoneduration
kind: property
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, watchOS 27.0+"
---

# previousZoneDuration

*Instance Property*

A property that contains the zone duration that just completed.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, watchOS 27.0+

```swift
@nonobjc final var previousZoneDuration: HKWorkoutZoneDuration? { get }
```

## Discussion

When this property contains `nil`, it’s the first zone entry for the workout.

## See Also

### Accessing zone data

- [`currentZoneDuration`](currentzoneduration.md) — A property that contains the zone duration just entered.
- [`zoneGroup`](zonegroup.md) — The zone group that contains the current duration data.
