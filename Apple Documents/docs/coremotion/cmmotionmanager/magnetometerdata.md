---
title: "magnetometerData"
path: /documentation/coremotion/cmmotionmanager/magnetometerdata
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/magnetometerdata
kind: property
module: Core Motion
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# magnetometerData

*Instance Property*

The latest sample of magnetometer data.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
var magnetometerData: CMMagnetometerData? { get }
```

## Discussion

If no magnetometer data is available, the value of this property is `nil`. An app that is receiving magnetometer data after calling [`startMagnetometerUpdates()`](startmagnetometerupdates().md) periodically checks the value of this property and processes the magnetometer data.

## See Also

### Managing Magnetometer Updates

- [`magnetometerUpdateInterval`](magnetometerupdateinterval.md) — The interval, in seconds, at which the system delivers magnetometer data to the block handler.
- [`startMagnetometerUpdates(to:withHandler:)`](startmagnetometerupdates(to_withhandler_)~7b423c.md) — Starts magnetometer updates on an operation queue and with a specified handler.
- [`startMagnetometerUpdates()`](startmagnetometerupdates().md) — Starts magnetometer updates without a block handler.
- [`stopMagnetometerUpdates()`](stopmagnetometerupdates().md) — Stops magnetometer updates.
- [`CMMagnetometerHandler`](../cmmagnetometerhandler.md) — The type of block callback for handling magnetometer data.
