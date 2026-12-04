---
title: "gyroUpdateInterval"
path: /documentation/coremotion/cmmotionmanager/gyroupdateinterval
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/gyroupdateinterval
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# gyroUpdateInterval

*Instance Property*

The interval, in seconds, for providing gyroscope updates to the block handler.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
var gyroUpdateInterval: TimeInterval { get set }
```

## Mentioned in

- [Getting raw gyroscope events](../getting-raw-gyroscope-events.md)

## Discussion

The system supplies gyroscope (that is, rotation rate) updates to the block handler specified in [`startGyroUpdates(to:withHandler:)`](startgyroupdates(to_withhandler_)~2fdd55.md) at regular intervals determined by the value of this property. The interval units are in seconds. The value of this property is capped to minimum and maximum values; the maximum value is determined by the maximum frequency supported by the hardware. If your app is sensitive to the intervals of gyroscope data, it should always check the timestamps of the delivered [`CMGyroData`](../cmgyrodata.md) instances to determine the true update interval.

## See Also

### Managing Gyroscope Updates

- [`startGyroUpdates(to:withHandler:)`](startgyroupdates(to_withhandler_)~2fdd55.md) — Starts gyroscope updates on an operation queue and with a specified handler.
- [`startGyroUpdates()`](startgyroupdates().md) — Starts gyroscope updates without a handler.
- [`stopGyroUpdates()`](stopgyroupdates().md) — Stops gyroscope updates.
- [`gyroData`](gyrodata.md) — The latest sample of gyroscope data.
- [`CMGyroHandler`](../cmgyrohandler.md) — The type of block callback for handling gyroscope data.
