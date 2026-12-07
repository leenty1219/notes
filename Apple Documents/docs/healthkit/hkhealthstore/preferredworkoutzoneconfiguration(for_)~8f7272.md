---
title: "preferredWorkoutZoneConfiguration(for:)"
path: /documentation/healthkit/hkhealthstore/preferredworkoutzoneconfiguration(for:)
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/preferredworkoutzoneconfiguration(for:)
kind: method
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# preferredWorkoutZoneConfiguration(for:)

*Instance Method*

Returns a person’s preferred zone configuration for a quantity type.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func preferredWorkoutZoneConfiguration(for quantityType: HKQuantityType) async throws -> HKWorkoutZoneConfiguration?
```

## Parameters

- `quantityType`: The quantity type for which to retrieve the preferred zone configuration.

## Return Value

The preferred zone configuration, or `nil` if the person hasn’t configured zones for the quantity type.

## Mentioned in

- [Accessing workout zone data](../accessing-workout-zone-data.md)

## Discussion

The system returns the person’s manually configured zones from Health Settings, or the system-generated zones if the person hasn’t set custom values. System-generated zones update periodically as the person’s health metrics change, however, the system preserves zones that the person configures. Use this method to display zone information that aligns with the person’s preferences across their workouts.

This method throws an error if the framework can’t retrieve the requested zone configuration.

## See Also

### Accessing the preferred units

- [`preferredUnits(for:completion:)`](preferredunits(for_completion_)~4a18ba.md) — Returns the user’s preferred units for the given quantity types.
- [`HKUserPreferencesDidChange`](../../foundation/nsnotification/name-swift.struct/hkuserpreferencesdidchange.md) — Notifies observers whenever the user changes his or her preferred units.
