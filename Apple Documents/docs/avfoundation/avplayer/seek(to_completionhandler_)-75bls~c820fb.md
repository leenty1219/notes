---
title: "seek(to:completionHandler:)"
path: /documentation/avfoundation/avplayer/seek(to:completionhandler:)-75bls
url: https://developer.apple.com/documentation/avfoundation/avplayer/seek(to:completionhandler:)-75bls
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# seek(to:completionHandler:)

*Instance Method*

Requests that the player seek to a specified time, and to notify you when the seek is complete.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func seek(to time: CMTime, completionHandler: @escaping @Sendable (Bool) -> Void)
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

Use this method to seek the current player item to the specified time and be notified when the operation completes. If the seek request completes without being interrupted (either by another seek request or by any other operation), the completion handler you provide is executed with the `finished` parameter set to [`true`](../../swift/true.md).

If another seek request is already in progress when you call this method, the completion handler for the in-progress seek request is executed immediately with the `finished` parameter set to [`false`](../../swift/false.md).

## See Also

### Seeking through media

- [`seek(to:)`](seek(to_)-87h2r~c0589a.md) — Requests that the player seek to a specified time.
- [`seek(to:toleranceBefore:toleranceAfter:)`](seek(to_tolerancebefore_toleranceafter_)~f869bf.md) — Requests that the player seek to a specified time with the amount of accuracy specified by the time tolerance values.
- [`seek(to:toleranceBefore:toleranceAfter:completionHandler:)`](seek(to_tolerancebefore_toleranceafter_completionhandler_)~6c33d3.md) — Requests that the player seek to a specified time with the amount of accuracy specified by the time tolerance values, and to notify you when the seek is complete.
- [`seek(to:)`](seek(to_)-9h9qr~842705.md) — Requests that the player seek to a specified date.
- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-wr1l~6f7fab.md) — Requests that the player seek to a specified date, and to notify you when the seek is complete.
