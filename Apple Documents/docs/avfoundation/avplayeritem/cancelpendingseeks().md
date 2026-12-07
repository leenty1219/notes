---
title: "cancelPendingSeeks()"
path: /documentation/avfoundation/avplayeritem/cancelpendingseeks()
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/cancelpendingseeks()
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# cancelPendingSeeks()

*Instance Method*

Cancels any pending seek requests and invokes the corresponding completion handlers if present.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func cancelPendingSeeks()
```

## Discussion

Use this method to cancel and release the completion handlers of pending seeks.

The `finished` parameter of the completion handlers will be set to [`false`](../../swift/false.md).

## See Also

### Seeking through media

- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-91gnw~5c890e.md) — Sets the current playback time to the specified time.
- [`seek(to:toleranceBefore:toleranceAfter:completionHandler:)`](seek(to_tolerancebefore_toleranceafter_completionhandler_)~6c33d3.md) — Sets the current playback time within a specified time bound and invokes the specified block when the seek operation completes or is interrupted.
- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-1dibq~8ac236.md) — Sets the current playback time to the time specified by the date object.
