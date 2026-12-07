---
title: "CMAccelerometerHandler"
path: /documentation/coremotion/cmaccelerometerhandler
url: https://developer.apple.com/documentation/coremotion/cmaccelerometerhandler
kind: typealias
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMAccelerometerHandler

*Type Alias*

The type of block callback for handling accelerometer data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
typealias CMAccelerometerHandler = (CMAccelerometerData?, (any Error)?) -> Void
```

## Discussion

Blocks of type `CMAccelerometerHandler` are called when there is accelerometer data to process. You pass the block into [`startAccelerometerUpdates(to:withHandler:)`](cmmotionmanager/startaccelerometerupdates(to_withhandler_)~db1c0f.md) as the second argument. Blocks of this type return no value but take two arguments:

- **`accelerometerData`**: An object that encapsulates a [`CMAcceleration`](cmacceleration.md) structure with fields holding acceleration values for the three axes of movement.
- **`error`**: An error object representing an error encountered in providing accelerometer updates. If an error occurs, you should stop accelerometer updates and inform the user of the problem. If there is no error, this argument is `nil`. Core Motion errors are of the [`CMErrorDomain`](cmerrordomain.md) domain and the [`CMError`](cmerror.md) type.

## See Also

### Managing Accelerometer Updates

- [`accelerometerUpdateInterval`](cmmotionmanager/accelerometerupdateinterval.md) — The interval, in seconds, for providing accelerometer updates to the block handler.
- [`startAccelerometerUpdates(to:withHandler:)`](cmmotionmanager/startaccelerometerupdates(to_withhandler_)~db1c0f.md) — Starts accelerometer updates on an operation queue and with a specified handler.
- [`startAccelerometerUpdates()`](cmmotionmanager/startaccelerometerupdates().md) — Starts accelerometer updates without a handler.
- [`stopAccelerometerUpdates()`](cmmotionmanager/stopaccelerometerupdates().md) — Stops accelerometer updates.
- [`accelerometerData`](cmmotionmanager/accelerometerdata.md) — The latest sample of accelerometer data.
