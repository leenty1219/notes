---
title: "seek(to:)"
path: /documentation/avfoundation/avplayeritem/seek(to:)-1dpto
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/seek(to:)-1dpto
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 11.0), iPadOS 4.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0)"
---

# seek(to:)

*Instance Method*

Sets the current playback time to the specified time.

**Availability:** iOS 4.0+ (deprecated 11.0), iPadOS 4.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0)

```swift
@MainActor func seek(to time: CMTime)
```

## Parameters

- `time`: The time to which to seek.

## Discussion

The time seeked to may differ from the specified time for efficiency. For sample accurate seeking see [`seek(to:toleranceBefore:toleranceAfter:)`](seek(to_tolerancebefore_toleranceafter_)~f869bf.md).

## See Also

### Related Documentation

- [`seek(to:toleranceBefore:toleranceAfter:completionHandler:)`](seek(to_tolerancebefore_toleranceafter_completionhandler_)~6c33d3.md) — Sets the current playback time within a specified time bound and invokes the specified block when the seek operation completes or is interrupted.
- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-91gnw~5c890e.md) — Sets the current playback time to the specified time.

### Seeking through media

- [`seek(to:toleranceBefore:toleranceAfter:)`](seek(to_tolerancebefore_toleranceafter_)~f869bf.md) — Sets the current playback time within a specified time bound. *(deprecated)*
- [`seek(to:)`](seek(to_)-5rt4x~593185.md) — Sets the current playback time to the time specified by the date object. *(deprecated)*
- [`seek(to:)`](seek(to_)-3s9d8~033be9.md) — Sets the current playback time to the time specified by the date object. *(deprecated)*
