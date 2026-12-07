---
title: "seek(to:toleranceBefore:toleranceAfter:completionHandler:)"
path: /documentation/avfoundation/avplayer/seek(to:tolerancebefore:toleranceafter:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avplayer/seek(to:tolerancebefore:toleranceafter:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# seek(to:toleranceBefore:toleranceAfter:completionHandler:)

*Instance Method*

Requests that the player seek to a specified time with the amount of accuracy specified by the time tolerance values, and to notify you when the seek is complete.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func seek(to time: CMTime, toleranceBefore: CMTime, toleranceAfter: CMTime, completionHandler: @escaping @Sendable (Bool) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
nonisolated func seek(to time: CMTime, toleranceBefore: CMTime, toleranceAfter: CMTime) async -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `time`: The time to which to seek.
- `toleranceBefore`: The tolerance allowed before `time`.
- `toleranceAfter`: The tolerance allowed after `time`.
- `completionHandler`: The block to invoke when the seek operation has either been completed or been interrupted.

  The block takes one argument:

  - **finished**: Indicated whether the seek operation completed.

## Discussion

Use this method to seek to a specified time for the current player item and to be notified when the seek operation is complete.

The time seeked to will be within the range `[time-beforeTolerance, time+afterTolerance]`, and may differ from the specified time for efficiency. You can request sample accurate seeking by passing a time value of`kCMTimeZero` for both `toleranceBefore` and `toleranceAfter`. Sample accurate seeking may incur additional decoding delay which can impact seeking performance.

Invoking this method with `toleranceBefore` set to [`positiveInfinity`](../../coremedia/cmtime/positiveinfinity.md) and `toleranceAfter` set to [`positiveInfinity`](../../coremedia/cmtime/positiveinfinity.md) is the same as invoking [`seek(to:)`](seek(to_)-87h2r~c0589a.md).

The completion handler for any prior seek request that is still in process will be invoked immediately with the `finished` parameter set to [`false`](../../swift/false.md). If the new request completes without being interrupted by another seek request or by any other operation the specified completion handler will be invoked with the `finished` parameter set to [`true`](../../swift/true.md).

## See Also

### Seeking through media

- [`seek(to:)`](seek(to_)-87h2r~c0589a.md) — Requests that the player seek to a specified time.
- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-75bls~c820fb.md) — Requests that the player seek to a specified time, and to notify you when the seek is complete.
- [`seek(to:toleranceBefore:toleranceAfter:)`](seek(to_tolerancebefore_toleranceafter_)~f869bf.md) — Requests that the player seek to a specified time with the amount of accuracy specified by the time tolerance values.
- [`seek(to:)`](seek(to_)-9h9qr~842705.md) — Requests that the player seek to a specified date.
- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-wr1l~6f7fab.md) — Requests that the player seek to a specified date, and to notify you when the seek is complete.
