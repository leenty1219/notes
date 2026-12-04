---
title: "stopAccelerometerUpdates()"
path: /documentation/coremotion/cmmotionmanager/stopaccelerometerupdates()
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/stopaccelerometerupdates()
kind: method
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# stopAccelerometerUpdates()

*Instance Method*

Stops accelerometer updates.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
func stopAccelerometerUpdates()
```

## See Also

### Managing Accelerometer Updates

- [`accelerometerUpdateInterval`](accelerometerupdateinterval.md) — The interval, in seconds, for providing accelerometer updates to the block handler.
- [`startAccelerometerUpdates(to:withHandler:)`](startaccelerometerupdates(to_withhandler_)~db1c0f.md) — Starts accelerometer updates on an operation queue and with a specified handler.
- [`startAccelerometerUpdates()`](startaccelerometerupdates().md) — Starts accelerometer updates without a handler.
- [`accelerometerData`](accelerometerdata.md) — The latest sample of accelerometer data.
- [`CMAccelerometerHandler`](../cmaccelerometerhandler.md) — The type of block callback for handling accelerometer data.
