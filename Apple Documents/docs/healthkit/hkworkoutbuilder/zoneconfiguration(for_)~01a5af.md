---
title: "zoneConfiguration(for:)"
path: /documentation/healthkit/hkworkoutbuilder/zoneconfiguration(for:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/zoneconfiguration(for:)
kind: method
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# zoneConfiguration(for:)

*Instance Method*

Returns the zone configuration for the specified quantity type.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func zoneConfiguration(for quantityType: HKQuantityType) async throws -> HKWorkoutZoneConfiguration?
```

## Parameters

- `quantityType`: The quantity type for which to retrieve the configuration.

## Return Value

This method returns a custom configuration set by `setZoneConfiguration(_:for:)`, if it exists. Otherwise, this method returns the person’s preferred workout zone configuration from the health store.

## Discussion

This method throws an error if the framework can’t retrieve a zone configuration for the given quantity type.

## See Also

### Configuring zone data

- [`setCustomZoneConfiguration(_:for:)`](setcustomzoneconfiguration(__for_)~da58c6.md) — Overrides the preferred zone configuration with a custom zone for the current workout.
- [`zoneGroup(for:)`](zonegroup(for_)~fc486f.md) — Returns the current zone group for the specified quantity type.
