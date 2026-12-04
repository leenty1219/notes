---
title: "addBoundaryTimeObserver(forTimes:queue:using:)"
path: /documentation/avfoundation/avsamplebufferrendersynchronizer/addboundarytimeobserver(fortimes:queue:using:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrendersynchronizer/addboundarytimeobserver(fortimes:queue:using:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# addBoundaryTimeObserver(forTimes:queue:using:)

*Instance Method*

Requests invocation of a block when specified times are traversed during normal rendering.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func addBoundaryTimeObserver(forTimes times: [NSValue], queue: dispatch_queue_t?, using block: @escaping @Sendable () -> Void) -> Any
```

## Parameters

- `times`: An array containing the times for which the observer requests notification.
- `queue`: The serial queue the block should be unqueued on. If you pass `NULL`, the main queue is used. Passing a concurrent queue results in undefined behavior.
- `block`: The block to be invoked when any of the specified times is crossed during normal rendering.

## Return Value

An object that conforms to [`NSObject`](../../objectivec/nsobject-swift.class.md). You must retain this value as long as you want the time observer to be invoked by the synchronizer. Pass this object to [`removeTimeObserver(_:)`](removetimeobserver(__)~7b03f0.md) to cancel time observation.

## Discussion

Always pair a call to this method with a call to [`removeTimeObserver(_:)`](removetimeobserver(__)~7b03f0.md). Releasing the observer without calling `removeTimeObserver(_:)` results in undefined behavior.

## See Also

### Observing time

- [`addPeriodicTimeObserver(forInterval:queue:using:)`](addperiodictimeobserver(forinterval_queue_using_)~e3ea40.md) — Requests invocation of a block during rendering at specified time intervals.
- [`removeTimeObserver(_:)`](removetimeobserver(__)~7b03f0.md) — Cancels the specified time observer.
