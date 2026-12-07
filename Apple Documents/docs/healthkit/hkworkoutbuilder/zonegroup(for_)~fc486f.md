---
title: "zoneGroup(for:)"
path: /documentation/healthkit/hkworkoutbuilder/zonegroup(for:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/zonegroup(for:)
kind: method
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# zoneGroup(for:)

*Instance Method*

Returns the current zone group for the specified quantity type.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func zoneGroup(for quantityType: HKQuantityType) -> HKWorkoutZoneGroup?
```

## Parameters

- `quantityType`: The quantity type for which to retrieve zone information.

## Return Value

The zone group with current time-in-zone data, or `nil` if no zone information is available.

## Discussion

This method provides real-time zone duration calculations during an active workout. The durations update as the system processes new samples.

## See Also

### Configuring zone data

- [`setCustomZoneConfiguration(_:for:)`](setcustomzoneconfiguration(__for_)~da58c6.md) — Overrides the preferred zone configuration with a custom zone for the current workout.
- [`zoneConfiguration(for:)`](zoneconfiguration(for_)~01a5af.md) — Returns the zone configuration for the specified quantity type.
