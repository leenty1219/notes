---
title: "defaultMediaDataStorage"
path: /documentation/avfoundation/avmutablemovie/defaultmediadatastorage
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/defaultmediadatastorage
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# defaultMediaDataStorage

*Instance Property*

The default storage container for media data that you add to a movie.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
@NSCopying var defaultMediaDataStorage: AVMediaDataStorage? { get set }
```

## Discussion

This value specifies a location to write sample data that you add to a movie, for any track for whose [`mediaDataStorage`](../avmutablemovietrack/mediadatastorage.md) property is `nil`.

## See Also

### Configuring a movie

- [`isModified`](ismodified.md) — A Boolean value that indicates whether the movie is in a modified state.
- [`timescale`](timescale.md) — The time scale of the movie.
- [`interleavingPeriod`](interleavingperiod.md) — A time period indicating the duration for interleaving runs of samples for each track.
