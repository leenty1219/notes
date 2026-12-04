---
title: "zoneGroup"
path: /documentation/healthkit/hkliveworkoutzoneupdate/zonegroup
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutzoneupdate/zonegroup
kind: property
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, watchOS 27.0+"
---

# zoneGroup

*Instance Property*

The zone group that contains the current duration data.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, watchOS 27.0+

```swift
@nonobjc final var zoneGroup: HKWorkoutZoneGroup? { get }
```

## See Also

### Accessing zone data

- [`currentZoneDuration`](currentzoneduration.md) — A property that contains the zone duration just entered.
- [`previousZoneDuration`](previouszoneduration.md) — A property that contains the zone duration that just completed.
