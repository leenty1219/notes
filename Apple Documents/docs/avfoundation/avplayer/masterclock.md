---
title: "masterClock"
path: /documentation/avfoundation/avplayer/masterclock
url: https://developer.apple.com/documentation/avfoundation/avplayer/masterclock
kind: property
module: AVFoundation
platforms: "iOS 6.0+ (deprecated 18.0), iPadOS 6.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.8+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0), watchOS 1.0+ (deprecated 11.0)"
---

# masterClock

*Instance Property*

The host clock for item time bases.

**Availability:** iOS 6.0+ (deprecated 18.0), iPadOS 6.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.8+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0), watchOS 1.0+ (deprecated 11.0)

```swift
nonisolated var masterClock: CMClock? { get set }
```

## Discussion

The default value of this property is `NULL`, which means that the host clock is the automatic choice. When non-`NULL`, this property overrides the automatic choice of host clock for item time bases. This is most useful when you’re synchronizing video-only movies with audio from another source.

> **Important**
>
>  If you specify a host clock other than the appropriate audio device’s clock, the audio may drift out of sync.

## See Also

### Synchronizing multiple players

- [`setRate(_:time:atHostTime:)`](setrate(__time_athosttime_)~012339.md) — Synchronizes the playback rate and time of the current item with an external source.
- [`preroll(atRate:completionHandler:)`](preroll(atrate_completionhandler_)~e6c3a7.md) — Begins loading media data to prime the media pipelines for playback.
- [`cancelPendingPrerolls()`](cancelpendingprerolls().md) — Cancels any pending preroll requests and invokes the corresponding completion handlers, if present.
- [`sourceClock`](sourceclock.md) — A clock the player uses for item time bases.
