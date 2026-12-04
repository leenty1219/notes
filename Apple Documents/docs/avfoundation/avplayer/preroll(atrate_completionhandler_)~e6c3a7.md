---
title: "preroll(atRate:completionHandler:)"
path: /documentation/avfoundation/avplayer/preroll(atrate:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avplayer/preroll(atrate:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# preroll(atRate:completionHandler:)

*Instance Method*

Begins loading media data to prime the media pipelines for playback.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func preroll(atRate rate: Float, completionHandler: (@Sendable (Bool) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
nonisolated func preroll(atRate rate: Float) async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `rate`: The playback rate to use when determining how much data to load.
- `completionHandler`: A block to execute when the player finishes the load attempt. This block takes a single Boolean parameter that contains [`true`](../../swift/true.md) if the data was loaded or [`false`](../../swift/false.md) if there was a problem. For example, the value might be [`false`](../../swift/false.md) if the preroll was interrupted by a time change or incompatible rate change.

## Discussion

This method loads data starting at the item’s current playback time. The current rate for the playback item should always be 0 prior to calling this method. After the method calls the completion handler, you can change the item’s playback rate to begin playback.

If the player object is not ready to play (its [`status`](status-swift.property.md) property is not [`AVPlayer.Status.readyToPlay`](status-swift.enum/readytoplay.md)), this method throws an exception.

## See Also

### Synchronizing multiple players

- [`setRate(_:time:atHostTime:)`](setrate(__time_athosttime_)~012339.md) — Synchronizes the playback rate and time of the current item with an external source.
- [`cancelPendingPrerolls()`](cancelpendingprerolls().md) — Cancels any pending preroll requests and invokes the corresponding completion handlers, if present.
- [`sourceClock`](sourceclock.md) — A clock the player uses for item time bases.
- [`masterClock`](masterclock.md) — The host clock for item time bases. *(deprecated)*
