---
title: "proximity"
path: /documentation/corelocation/clbeacon/proximity
url: https://developer.apple.com/documentation/corelocation/clbeacon/proximity
kind: property
module: Core Location
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# proximity

*Instance Property*

The relative distance to the beacon.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
var proximity: CLProximity { get }
```

## Discussion

The value in this property gives a general sense of the relative distance to the beacon. Use it to quickly identify beacons that are nearer to the user rather than farther away.

## See Also

### Determining the distance to the beacon

- [`CLProximity`](../clproximity.md) — Constants that reflect the relative distance to a beacon.
- [`accuracy`](accuracy.md) — The accuracy of the proximity value, measured in meters from the beacon.
- [`rssi`](rssi.md) — The received signal strength of the beacon, measured in decibels.
