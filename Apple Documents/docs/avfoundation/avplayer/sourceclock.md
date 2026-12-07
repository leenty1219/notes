---
title: "sourceClock"
path: /documentation/avfoundation/avplayer/sourceclock
url: https://developer.apple.com/documentation/avfoundation/avplayer/sourceclock
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# sourceClock

*Instance Property*

A clock the player uses for item time bases.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
nonisolated var sourceClock: CMClock? { get set }
```

## Discussion

The default value is `nil`. Setting an explicit source clock is useful to synchronize video-only movies with audio that plays through a different audio device.

> **Important**
>
>  Specifying a source clock for a device other than the one playing audio may cause audio to drift out of sync.

## See Also

### Synchronizing multiple players

- [`setRate(_:time:atHostTime:)`](setrate(__time_athosttime_)~012339.md) — Synchronizes the playback rate and time of the current item with an external source.
- [`preroll(atRate:completionHandler:)`](preroll(atrate_completionhandler_)~e6c3a7.md) — Begins loading media data to prime the media pipelines for playback.
- [`cancelPendingPrerolls()`](cancelpendingprerolls().md) — Cancels any pending preroll requests and invokes the corresponding completion handlers, if present.
- [`masterClock`](masterclock.md) — The host clock for item time bases. *(deprecated)*
