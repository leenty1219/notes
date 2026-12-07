---
title: "currentZoneDuration"
path: /documentation/healthkit/hkliveworkoutzoneupdate/currentzoneduration
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutzoneupdate/currentzoneduration
kind: property
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, watchOS 27.0+"
---

# currentZoneDuration

*Instance Property*

A property that contains the zone duration just entered.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, watchOS 27.0+

```swift
@nonobjc final var currentZoneDuration: HKWorkoutZoneDuration? { get }
```

## Discussion

When this property is `nil`, no zone is currently active.

## See Also

### Accessing zone data

- [`previousZoneDuration`](previouszoneduration.md) — A property that contains the zone duration that just completed.
- [`zoneGroup`](zonegroup.md) — The zone group that contains the current duration data.
