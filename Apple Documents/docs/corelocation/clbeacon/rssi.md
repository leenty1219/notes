---
title: "rssi"
path: /documentation/corelocation/clbeacon/rssi
url: https://developer.apple.com/documentation/corelocation/clbeacon/rssi
kind: property
module: Core Location
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.15+"
---

# rssi

*Instance Property*

The received signal strength of the beacon, measured in decibels.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.15+

```swift
var rssi: Int { get }
```

## Discussion

This value is the average signal strength of the samples received since Core Location last reported the range of the beacon to your app.

Use this value for calibrating beacon transmission power.

## See Also

### Determining the distance to the beacon

- [`proximity`](proximity.md) — The relative distance to the beacon.
- [`CLProximity`](../clproximity.md) — Constants that reflect the relative distance to a beacon.
- [`accuracy`](accuracy.md) — The accuracy of the proximity value, measured in meters from the beacon.
