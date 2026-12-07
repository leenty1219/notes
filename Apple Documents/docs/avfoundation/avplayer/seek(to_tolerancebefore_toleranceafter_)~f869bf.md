---
title: "seek(to:toleranceBefore:toleranceAfter:)"
path: /documentation/avfoundation/avplayer/seek(to:tolerancebefore:toleranceafter:)
url: https://developer.apple.com/documentation/avfoundation/avplayer/seek(to:tolerancebefore:toleranceafter:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# seek(to:toleranceBefore:toleranceAfter:)

*Instance Method*

Requests that the player seek to a specified time with the amount of accuracy specified by the time tolerance values.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated func seek(to time: CMTime, toleranceBefore: CMTime, toleranceAfter: CMTime)
```

## Parameters

- `time`: A time to seek to.
- `toleranceBefore`: A tolerance before the target time to allow.
- `toleranceAfter`: A tolerance after the target time to allow.

## Mentioned in

- [Controlling the transport behavior of a player](../controlling-the-transport-behavior-of-a-player.md)

## Discussion

The player seeks within the range `[time-beforeTolerance, time+afterTolerance]`, and may differ from the specified time for efficiency. You can request sample accurate seeking by passing a time value of`kCMTimeZero` for both `toleranceBefore` and `toleranceAfter`. Sample accurate seeking may incur additional decoding delay which can impact seeking performance.

Passing `kCMTimePositiveInfinity` for both `toleranceBefore` and `toleranceAfter` is the same as messaging [`seek(to:)`](seek(to_)-87h2r~c0589a.md) directly.

## See Also

### Seeking through media

- [`seek(to:)`](seek(to_)-87h2r~c0589a.md) — Requests that the player seek to a specified time.
- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-75bls~c820fb.md) — Requests that the player seek to a specified time, and to notify you when the seek is complete.
- [`seek(to:toleranceBefore:toleranceAfter:completionHandler:)`](seek(to_tolerancebefore_toleranceafter_completionhandler_)~6c33d3.md) — Requests that the player seek to a specified time with the amount of accuracy specified by the time tolerance values, and to notify you when the seek is complete.
- [`seek(to:)`](seek(to_)-9h9qr~842705.md) — Requests that the player seek to a specified date.
- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-wr1l~6f7fab.md) — Requests that the player seek to a specified date, and to notify you when the seek is complete.
