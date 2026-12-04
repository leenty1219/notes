---
title: "seek(to:)"
path: /documentation/avfoundation/avplayer/seek(to:)-87h2r
url: https://developer.apple.com/documentation/avfoundation/avplayer/seek(to:)-87h2r
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# seek(to:)

*Instance Method*

Requests that the player seek to a specified time.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated func seek(to time: CMTime)
```

## Parameters

- `time`: The time to which to seek.

## Mentioned in

- [Controlling the transport behavior of a player](../controlling-the-transport-behavior-of-a-player.md)
- [Presenting chapter markers](../presenting-chapter-markers.md)

## Discussion

The time to which the player seeks may differ from the specified requested time for efficiency. For sample accurate seeking see [`seek(to:toleranceBefore:toleranceAfter:)`](seek(to_tolerancebefore_toleranceafter_)~f869bf.md).

## See Also

### Seeking through media

- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-75bls~c820fb.md) — Requests that the player seek to a specified time, and to notify you when the seek is complete.
- [`seek(to:toleranceBefore:toleranceAfter:)`](seek(to_tolerancebefore_toleranceafter_)~f869bf.md) — Requests that the player seek to a specified time with the amount of accuracy specified by the time tolerance values.
- [`seek(to:toleranceBefore:toleranceAfter:completionHandler:)`](seek(to_tolerancebefore_toleranceafter_completionhandler_)~6c33d3.md) — Requests that the player seek to a specified time with the amount of accuracy specified by the time tolerance values, and to notify you when the seek is complete.
- [`seek(to:)`](seek(to_)-9h9qr~842705.md) — Requests that the player seek to a specified date.
- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-wr1l~6f7fab.md) — Requests that the player seek to a specified date, and to notify you when the seek is complete.
