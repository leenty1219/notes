---
title: "gyroData"
path: /documentation/coremotion/cmmotionmanager/gyrodata
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/gyrodata
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# gyroData

*Instance Property*

The latest sample of gyroscope data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
var gyroData: CMGyroData? { get }
```

## Mentioned in

- [Getting raw gyroscope events](../getting-raw-gyroscope-events.md)

## Discussion

If no gyroscope data is available, the value of this property is `nil`. An app that is receiving gyroscope data after calling [`startGyroUpdates()`](startgyroupdates().md) periodically checks the value of this property and processes the gyroscope data.

## See Also

### Managing Gyroscope Updates

- [`gyroUpdateInterval`](gyroupdateinterval.md) — The interval, in seconds, for providing gyroscope updates to the block handler.
- [`startGyroUpdates(to:withHandler:)`](startgyroupdates(to_withhandler_)~2fdd55.md) — Starts gyroscope updates on an operation queue and with a specified handler.
- [`startGyroUpdates()`](startgyroupdates().md) — Starts gyroscope updates without a handler.
- [`stopGyroUpdates()`](stopgyroupdates().md) — Stops gyroscope updates.
- [`CMGyroHandler`](../cmgyrohandler.md) — The type of block callback for handling gyroscope data.
