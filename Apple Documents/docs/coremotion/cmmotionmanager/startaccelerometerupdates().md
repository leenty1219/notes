---
title: "startAccelerometerUpdates()"
path: /documentation/coremotion/cmmotionmanager/startaccelerometerupdates()
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/startaccelerometerupdates()
kind: method
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# startAccelerometerUpdates()

*Instance Method*

Starts accelerometer updates without a handler.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
func startAccelerometerUpdates()
```

## Mentioned in

- [Getting raw accelerometer events](../getting-raw-accelerometer-events.md)

## Discussion

You can get the latest accelerometer data through the [`accelerometerData`](accelerometerdata.md) property. You must call [`stopAccelerometerUpdates()`](stopaccelerometerupdates().md) when you no longer want your app to process accelerometer updates.

## See Also

### Managing Accelerometer Updates

- [`accelerometerUpdateInterval`](accelerometerupdateinterval.md) — The interval, in seconds, for providing accelerometer updates to the block handler.
- [`startAccelerometerUpdates(to:withHandler:)`](startaccelerometerupdates(to_withhandler_)~db1c0f.md) — Starts accelerometer updates on an operation queue and with a specified handler.
- [`stopAccelerometerUpdates()`](stopaccelerometerupdates().md) — Stops accelerometer updates.
- [`accelerometerData`](accelerometerdata.md) — The latest sample of accelerometer data.
- [`CMAccelerometerHandler`](../cmaccelerometerhandler.md) — The type of block callback for handling accelerometer data.
