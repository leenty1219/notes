---
title: "startMagnetometerUpdates(to:withHandler:)"
path: /documentation/coremotion/cmmotionmanager/startmagnetometerupdates(to:withhandler:)
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/startmagnetometerupdates(to:withhandler:)
kind: method
module: Core Motion
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# startMagnetometerUpdates(to:withHandler:)

*Instance Method*

Starts magnetometer updates on an operation queue and with a specified handler.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
func startMagnetometerUpdates(to queue: OperationQueue, withHandler handler: @escaping CMMagnetometerHandler)
```

## Parameters

- `queue`: An operation queue provided by the caller. Because the processed events might arrive at a high rate, using the main operation queue is not recommended.
- `handler`: A block that is invoked with each update to handle new magnetometer data. The block must conform to the [`CMMagnetometerHandler`](../cmmagnetometerhandler.md) type.

## Discussion

You must call [`stopMagnetometerUpdates()`](stopmagnetometerupdates().md) when you no longer want your app to process magnetometer updates.

## See Also

### Managing Magnetometer Updates

- [`magnetometerUpdateInterval`](magnetometerupdateinterval.md) — The interval, in seconds, at which the system delivers magnetometer data to the block handler.
- [`startMagnetometerUpdates()`](startmagnetometerupdates().md) — Starts magnetometer updates without a block handler.
- [`stopMagnetometerUpdates()`](stopmagnetometerupdates().md) — Stops magnetometer updates.
- [`magnetometerData`](magnetometerdata.md) — The latest sample of magnetometer data.
- [`CMMagnetometerHandler`](../cmmagnetometerhandler.md) — The type of block callback for handling magnetometer data.
