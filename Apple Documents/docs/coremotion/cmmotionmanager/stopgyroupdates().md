---
title: "stopGyroUpdates()"
path: /documentation/coremotion/cmmotionmanager/stopgyroupdates()
url: https://developer.apple.com/documentation/coremotion/cmmotionmanager/stopgyroupdates()
kind: method
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# stopGyroUpdates()

*Instance Method*

Stops gyroscope updates.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
func stopGyroUpdates()
```

## See Also

### Managing Gyroscope Updates

- [`gyroUpdateInterval`](gyroupdateinterval.md) — The interval, in seconds, for providing gyroscope updates to the block handler.
- [`startGyroUpdates(to:withHandler:)`](startgyroupdates(to_withhandler_)~2fdd55.md) — Starts gyroscope updates on an operation queue and with a specified handler.
- [`startGyroUpdates()`](startgyroupdates().md) — Starts gyroscope updates without a handler.
- [`gyroData`](gyrodata.md) — The latest sample of gyroscope data.
- [`CMGyroHandler`](../cmgyrohandler.md) — The type of block callback for handling gyroscope data.
