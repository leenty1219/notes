---
title: "accelerometerData"
path: /documentation/coremotion/cmmotionmanager/accelerometerdata
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/accelerometerdata
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# accelerometerData

*Instance Property*

The latest sample of accelerometer data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
var accelerometerData: CMAccelerometerData? { get }
```

## Mentioned in

- [Getting raw accelerometer events](../getting-raw-accelerometer-events.md)

## Discussion

If no accelerometer data is available, the value of this property is `nil`. An app that is receiving accelerometer data after calling [`startAccelerometerUpdates()`](startaccelerometerupdates().md) periodically checks the value of this property and processes the acceleration data.

## See Also

### Managing Accelerometer Updates

- [`accelerometerUpdateInterval`](accelerometerupdateinterval.md) — The interval, in seconds, for providing accelerometer updates to the block handler.
- [`startAccelerometerUpdates(to:withHandler:)`](startaccelerometerupdates(to_withhandler_)~db1c0f.md) — Starts accelerometer updates on an operation queue and with a specified handler.
- [`startAccelerometerUpdates()`](startaccelerometerupdates().md) — Starts accelerometer updates without a handler.
- [`stopAccelerometerUpdates()`](stopaccelerometerupdates().md) — Stops accelerometer updates.
- [`CMAccelerometerHandler`](../cmaccelerometerhandler.md) — The type of block callback for handling accelerometer data.
