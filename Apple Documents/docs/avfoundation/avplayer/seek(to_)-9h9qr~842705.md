---
title: "seek(to:)"
path: /documentation/avfoundation/avplayer/seek(to:)-9h9qr
url: https://developer.apple.com/documentation/avfoundation/avplayer/seek(to:)-9h9qr
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# seek(to:)

*Instance Method*

Requests that the player seek to a specified date.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
nonisolated func seek(to date: Date)
```

## Parameters

- `date`: The time to which to seek.

## Discussion

The time to which the player seeks may differ from the specified `date` for efficiency. For sample accurate seeking see [`seek(to:toleranceBefore:toleranceAfter:)`](seek(to_tolerancebefore_toleranceafter_)~f869bf.md).

## See Also

### Seeking through media

- [`seek(to:)`](seek(to_)-87h2r~c0589a.md) — Requests that the player seek to a specified time.
- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-75bls~c820fb.md) — Requests that the player seek to a specified time, and to notify you when the seek is complete.
- [`seek(to:toleranceBefore:toleranceAfter:)`](seek(to_tolerancebefore_toleranceafter_)~f869bf.md) — Requests that the player seek to a specified time with the amount of accuracy specified by the time tolerance values.
- [`seek(to:toleranceBefore:toleranceAfter:completionHandler:)`](seek(to_tolerancebefore_toleranceafter_completionhandler_)~6c33d3.md) — Requests that the player seek to a specified time with the amount of accuracy specified by the time tolerance values, and to notify you when the seek is complete.
- [`seek(to:completionHandler:)`](seek(to_completionhandler_)-wr1l~6f7fab.md) — Requests that the player seek to a specified date, and to notify you when the seek is complete.
