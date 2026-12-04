---
title: "currentTime()"
path: /documentation/avfoundation/avplayer/currenttime()
url: https://developer.apple.com/documentation/avfoundation/avplayer/currenttime()
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# currentTime()

*Instance Method*

Returns the current time of the current player item.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated func currentTime() -> CMTime
```

## Return Value

The current time of the current player item.

## Discussion

This property isn’t key-value observable. To observe the player’s time, use [`addPeriodicTimeObserver(forInterval:queue:using:)`](addperiodictimeobserver(forinterval_queue_using_)~e3ea40.md) or [`addBoundaryTimeObserver(forTimes:queue:using:)`](addboundarytimeobserver(fortimes_queue_using_)~692c0f.md).

## See Also

### Observing playback time

- [`addPeriodicTimeObserver(forInterval:queue:using:)`](addperiodictimeobserver(forinterval_queue_using_)~e3ea40.md) — Requests the periodic invocation of a given block during playback to report changing time.
- [`addBoundaryTimeObserver(forTimes:queue:using:)`](addboundarytimeobserver(fortimes_queue_using_)~692c0f.md) — Requests the invocation of a block when specified times are traversed during normal playback.
- [`removeTimeObserver(_:)`](removetimeobserver(__)~7b03f0.md) — Cancels a previously registered periodic or boundary time observer.
