---
title: "cancelPendingPrerolls()"
path: /documentation/avfoundation/avplayer/cancelpendingprerolls()
url: https://developer.apple.com/documentation/avfoundation/avplayer/cancelpendingprerolls()
kind: method
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# cancelPendingPrerolls()

*Instance Method*

Cancels any pending preroll requests and invokes the corresponding completion handlers, if present.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
nonisolated func cancelPendingPrerolls()
```

## Discussion

This method cancels and releases the completion handlers for any pending prerolls. The finished parameter of the completion handlers passed to [`preroll(atRate:completionHandler:)`](preroll(atrate_completionhandler_)~e6c3a7.md) will be set to `false`.

## See Also

### Synchronizing multiple players

- [`setRate(_:time:atHostTime:)`](setrate(__time_athosttime_)~012339.md) — Synchronizes the playback rate and time of the current item with an external source.
- [`preroll(atRate:completionHandler:)`](preroll(atrate_completionhandler_)~e6c3a7.md) — Begins loading media data to prime the media pipelines for playback.
- [`sourceClock`](sourceclock.md) — A clock the player uses for item time bases.
- [`masterClock`](masterclock.md) — The host clock for item time bases. *(deprecated)*
