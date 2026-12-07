---
title: "magnetometerUpdateInterval"
path: /documentation/coremotion/cmmotionmanager/magnetometerupdateinterval
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/magnetometerupdateinterval
kind: property
module: Core Motion
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# magnetometerUpdateInterval

*Instance Property*

The interval, in seconds, at which the system delivers magnetometer data to the block handler.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
var magnetometerUpdateInterval: TimeInterval { get set }
```

## Discussion

The supplies magnetometer data to the block handler specified in [`startMagnetometerUpdates(to:withHandler:)`](startmagnetometerupdates(to_withhandler_)~7b423c.md) at regular intervals determined by the value of this property. The interval unit are in seconds. The value of this property is capped to minimum and maximum values; the maximum value is determined by the maximum frequency supported by the hardware. If your app is sensitive to the intervals of magnetometer data, it should always check the timestamps of the delivered [`CMMagnetometerData`](../cmmagnetometerdata.md) instances to determine the true update interval.

## See Also

### Managing Magnetometer Updates

- [`startMagnetometerUpdates(to:withHandler:)`](startmagnetometerupdates(to_withhandler_)~7b423c.md) — Starts magnetometer updates on an operation queue and with a specified handler.
- [`startMagnetometerUpdates()`](startmagnetometerupdates().md) — Starts magnetometer updates without a block handler.
- [`stopMagnetometerUpdates()`](stopmagnetometerupdates().md) — Stops magnetometer updates.
- [`magnetometerData`](magnetometerdata.md) — The latest sample of magnetometer data.
- [`CMMagnetometerHandler`](../cmmagnetometerhandler.md) — The type of block callback for handling magnetometer data.
