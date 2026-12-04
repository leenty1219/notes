---
title: "distance"
path: /documentation/coremotion/cmpedometerdata/distance
url: https://developer.apple.com/documentation/coremotion/cmpedometerdata/distance
kind: property
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# distance

*Instance Property*

The estimated distance (in meters) traveled by the user.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
var distance: NSNumber? { get }
```

## Discussion

This value reflects the distance traveled while walking and running. The value in this property may be `nil` if distance estimation is not supported on the current device.

## See Also

### Getting the Pedestrian Data

- [`numberOfSteps`](numberofsteps.md) — The number of steps taken by the user.
- [`averageActivePace`](averageactivepace.md) — The average pace of the user, measured in seconds per meter.
- [`currentPace`](currentpace.md) — The current pace of the user, measured in seconds per meter.
- [`currentCadence`](currentcadence.md) — The rate at which steps are taken, measured in steps per second.
