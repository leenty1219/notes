---
title: "seek(to:completionHandler:)"
path: /documentation/avfoundation/avplayeritem/seek(to:completionhandler:)-91gnw
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/seek(to:completionhandler:)-91gnw
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# seek(to:completionHandler:)

*Instance Method*

Sets the current playback time to the specified time.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func seek(to time: CMTime, completionHandler: (@Sendable (Bool) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
nonisolated func seek(to time: CMTime) async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `time`: The time to which to seek.
- `completionHandler`: The block to invoke when the seek operation has either been completed or been interrupted. The block takes one argument:

  - **finished**: Indicates whether the seek operation completed.

## Discussion

Use this method to seek to a specified time in the player item and be notified when the operation completes. If the seek request completes without being interrupted (either by another seek request or by any other operation), the completion handler you provide is executed with the `finished` parameter set to [`true`](../../swift/true.md).

If another seek request is already in progress when you call this method, the completion handler for the in-progress seek request is executed immediately with the `finished` parameter set to [`false`](../../swift/false.md).

## See Also

### Seeking through media

- [`seek(to:toleranceBefore:toleranceAfter:completionHandler:)`](seek(to_tolerancebefore_toleranceafter_completionhandler_)~6c33d3.md) — Sets the current playback time within a specified time bound and invokes the specified block when the seek operation completes or is interrupted.
- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-1dibq~8ac236.md) — Sets the current playback time to the time specified by the date object.
- [`cancelPendingSeeks()`](cancelpendingseeks().md) — Cancels any pending seek requests and invokes the corresponding completion handlers if present.
