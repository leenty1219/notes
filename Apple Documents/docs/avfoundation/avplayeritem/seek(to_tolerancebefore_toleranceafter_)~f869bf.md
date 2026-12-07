---
title: "seek(to:toleranceBefore:toleranceAfter:)"
path: /documentation/avfoundation/avplayeritem/seek(to:tolerancebefore:toleranceafter:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/seek(to:tolerancebefore:toleranceafter:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 11.0), iPadOS 4.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0)"
---

# seek(to:toleranceBefore:toleranceAfter:)

*Instance Method*

Sets the current playback time within a specified time bound.

**Availability:** iOS 4.0+ (deprecated 11.0), iPadOS 4.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0)

```swift
func seek(to time: CMTime, toleranceBefore: CMTime, toleranceAfter: CMTime)
```

## Parameters

- `time`: The time to which you would like to move the playback cursor.
- `toleranceBefore`: The tolerance allowed before `time`.
- `toleranceAfter`: The tolerance allowed after `time`.

## Discussion

The time seeked to will be within the range `[time-beforeTolerance, time+afterTolerance]`, and may differ from the specified time for efficiency. If you pass `kCMTimeZero` for both `toleranceBefore` and `toleranceAfter` (to request sample accurate seeking), you may incur additional decoding delay that impacts seeking performance.

Passing `kCMTimePositiveInfinity` for both `toleranceBefore` and `toleranceAfter` is the same as messaging [`seek(to:)`](seek(to_)-1dpto~446ed3.md) directly.

## See Also

### Related Documentation

- [`seek(to:toleranceBefore:toleranceAfter:completionHandler:)`](seek(to_tolerancebefore_toleranceafter_completionhandler_)~6c33d3.md) — Sets the current playback time within a specified time bound and invokes the specified block when the seek operation completes or is interrupted.
- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-91gnw~5c890e.md) — Sets the current playback time to the specified time.

### Seeking through media

- [`seek(to:)`](seek(to_)-1dpto~446ed3.md) — Sets the current playback time to the specified time. *(deprecated)*
- [`seek(to:)`](seek(to_)-5rt4x~593185.md) — Sets the current playback time to the time specified by the date object. *(deprecated)*
- [`seek(to:)`](seek(to_)-3s9d8~033be9.md) — Sets the current playback time to the time specified by the date object. *(deprecated)*
