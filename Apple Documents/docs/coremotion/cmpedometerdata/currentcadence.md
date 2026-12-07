---
title: "currentCadence"
path: /documentation/coremotion/cmpedometerdata/currentcadence
url: https://developer.apple.com/documentation/coremotion/cmpedometerdata/currentcadence
kind: property
module: Core Motion
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# currentCadence

*Instance Property*

The rate at which steps are taken, measured in steps per second.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
var currentCadence: NSNumber? { get }
```

## Discussion

During regular updates, this property is set to the user’s cadence. The value in this property is `nil` when you are performing a query for historical pedometer data or when cadence information is not yet available for the user. This property is also `nil` for devices that do not support the gathering of cadence data.

## See Also

### Getting the Pedestrian Data

- [`numberOfSteps`](numberofsteps.md) — The number of steps taken by the user.
- [`distance`](distance.md) — The estimated distance (in meters) traveled by the user.
- [`averageActivePace`](averageactivepace.md) — The average pace of the user, measured in seconds per meter.
- [`currentPace`](currentpace.md) — The current pace of the user, measured in seconds per meter.
