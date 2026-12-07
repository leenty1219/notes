---
title: "removeTimeObserver(_:)"
path: /documentation/avfoundation/avsamplebufferrendersynchronizer/removetimeobserver(_:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrendersynchronizer/removetimeobserver(_:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# removeTimeObserver(_:)

*Instance Method*

Cancels the specified time observer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func removeTimeObserver(_ observer: Any)
```

## Parameters

- `observer`: The time observer to be cancelled.

## Discussion

Use this method to explicitly cancel time observers added using [`addPeriodicTimeObserver(forInterval:queue:using:)`](addperiodictimeobserver(forinterval_queue_using_)~e3ea40.md) or [`addBoundaryTimeObserver(forTimes:queue:using:)`](addboundarytimeobserver(fortimes_queue_using_)~692c0f.md)

Upon return, the caller is guaranteed that no new time observer blocks will begin executing. Depending on the calling thread and the queue used to add the time observer, an in-flight block may continue to execute after this method returns. You can guarantee synchronous time observer removal by enqueuing the call to `removeTimeObserver:` on that queue. Call [`sync(execute:)`](../../dispatch/dispatchqueue/sync(execute_)-3segw~82807e.md) after `removeTimeObserver:` to wait for any in-flight blocks to finish executing.

## See Also

### Observing time

- [`addPeriodicTimeObserver(forInterval:queue:using:)`](addperiodictimeobserver(forinterval_queue_using_)~e3ea40.md) — Requests invocation of a block during rendering at specified time intervals.
- [`addBoundaryTimeObserver(forTimes:queue:using:)`](addboundarytimeobserver(fortimes_queue_using_)~692c0f.md) — Requests invocation of a block when specified times are traversed during normal rendering.
