---
title: "setCustomZoneConfiguration(_:for:)"
path: /documentation/healthkit/hkworkoutbuilder/setcustomzoneconfiguration(_:for:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/setcustomzoneconfiguration(_:for:)
kind: method
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# setCustomZoneConfiguration(_:for:)

*Instance Method*

Overrides the preferred zone configuration with a custom zone for the current workout.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func setCustomZoneConfiguration(_ configuration: HKWorkoutZoneConfiguration?, for quantityType: HKQuantityType) async throws
```

## Parameters

- `configuration`: The zone configuration to use, or `nil` to remove any custom configuration and use the person’s preferred zones.
- `quantityType`: The quantity type to which to apply the configuration.

## Mentioned in

- [Accessing workout zone data](../accessing-workout-zone-data.md)

## Discussion

Call this method before calling [`beginCollection(withStart:completion:)`](begincollection(withstart_completion_)~20cc9c.md) to apply custom zones. If you don’t set a custom configuration, the system uses the person’s preferred zone configuration from Health Settings for zone calculations. Custom configurations apply only to this workout and don’t modify the person’s preferred zones.

## See Also

### Configuring zone data

- [`zoneConfiguration(for:)`](zoneconfiguration(for_)~01a5af.md) — Returns the zone configuration for the specified quantity type.
- [`zoneGroup(for:)`](zonegroup(for_)~fc486f.md) — Returns the current zone group for the specified quantity type.
