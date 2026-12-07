---
title: "seek(to:toleranceBefore:toleranceAfter:completionHandler:)"
path: /documentation/avfoundation/avplayeritem/seek(to:tolerancebefore:toleranceafter:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/seek(to:tolerancebefore:toleranceafter:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# seek(to:toleranceBefore:toleranceAfter:completionHandler:)

*Instance Method*

Sets the current playback time within a specified time bound and invokes the specified block when the seek operation completes or is interrupted.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func seek(to time: CMTime, toleranceBefore: CMTime, toleranceAfter: CMTime, completionHandler: (@Sendable (Bool) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
nonisolated func seek(to time: CMTime, toleranceBefore: CMTime, toleranceAfter: CMTime) async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `time`: The time to which to seek.
- `toleranceBefore`: The temporal tolerance before `time`.

  Pass [`zero`](../../coremedia/cmtime/zero.md) to request sample accurate seeking (this may incur additional decoding delay).
- `toleranceAfter`: The temporal tolerance after `time`.

  Pass [`zero`](../../coremedia/cmtime/zero.md) to request sample accurate seeking (this may incur additional decoding delay).
- `completionHandler`: The block to invoke when the seek operation has finished.

## Discussion

Use this method to seek to a specified time for the item.

The time seeked to will be within the range `[time-toleranceBefore, time+toleranceAfter]` and may differ from `time` for efficiency.

Invoking this method with [`positiveInfinity`](../../coremedia/cmtime/positiveinfinity.md) for `toleranceBefore` and `toleranceAfter` is the same as invoking [`seek(to:completionHandler:)`](seek(to_completionhandler_)-91gnw~5c890e.md) directly.

Seeking is constrained by the collection of seekable time ranges. If you seek to a time outside all of the seekable ranges, the seek will result in a current time within the seekable ranges.

## See Also

### Seeking through media

- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-91gnw~5c890e.md) — Sets the current playback time to the specified time.
- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-1dibq~8ac236.md) — Sets the current playback time to the time specified by the date object.
- [`cancelPendingSeeks()`](cancelpendingseeks().md) — Cancels any pending seek requests and invokes the corresponding completion handlers if present.
