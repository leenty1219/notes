---
title: "stopMagnetometerUpdates()"
path: /documentation/coremotion/cmmotionmanager/stopmagnetometerupdates()
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/stopmagnetometerupdates()
kind: method
module: Core Motion
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# stopMagnetometerUpdates()

*Instance Method*

Stops magnetometer updates.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
func stopMagnetometerUpdates()
```

## See Also

### Managing Magnetometer Updates

- [`magnetometerUpdateInterval`](magnetometerupdateinterval.md) — The interval, in seconds, at which the system delivers magnetometer data to the block handler.
- [`startMagnetometerUpdates(to:withHandler:)`](startmagnetometerupdates(to_withhandler_)~7b423c.md) — Starts magnetometer updates on an operation queue and with a specified handler.
- [`startMagnetometerUpdates()`](startmagnetometerupdates().md) — Starts magnetometer updates without a block handler.
- [`magnetometerData`](magnetometerdata.md) — The latest sample of magnetometer data.
- [`CMMagnetometerHandler`](../cmmagnetometerhandler.md) — The type of block callback for handling magnetometer data.
