---
title: "startGyroUpdates()"
path: /documentation/coremotion/cmmotionmanager/startgyroupdates()
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/startgyroupdates()
kind: method
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# startGyroUpdates()

*Instance Method*

Starts gyroscope updates without a handler.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
func startGyroUpdates()
```

## Mentioned in

- [Getting raw gyroscope events](../getting-raw-gyroscope-events.md)

## Discussion

You can get the latest gyroscope data through the [`gyroData`](gyrodata.md) property. You must call [`stopGyroUpdates()`](stopgyroupdates().md) when you no longer want your app to process gyroscope updates.

## See Also

### Managing Gyroscope Updates

- [`gyroUpdateInterval`](gyroupdateinterval.md) — The interval, in seconds, for providing gyroscope updates to the block handler.
- [`startGyroUpdates(to:withHandler:)`](startgyroupdates(to_withhandler_)~2fdd55.md) — Starts gyroscope updates on an operation queue and with a specified handler.
- [`stopGyroUpdates()`](stopgyroupdates().md) — Stops gyroscope updates.
- [`gyroData`](gyrodata.md) — The latest sample of gyroscope data.
- [`CMGyroHandler`](../cmgyrohandler.md) — The type of block callback for handling gyroscope data.
