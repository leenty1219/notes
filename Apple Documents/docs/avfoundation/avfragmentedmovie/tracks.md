---
title: "tracks"
path: /documentation/avfoundation/avfragmentedmovie/tracks
url: https://developer.apple.com/documentation/avfoundation/avfragmentedmovie/tracks
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+"
---

# tracks

*Instance Property*

The tracks that a movie contains.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+

```swift
var tracks: [AVFragmentedMovieTrack] { get }
```

## See Also

### Accessing tracks

- [`track(withTrackID:)`](track(withtrackid_)~8a9e8c.md) — Retrieves a track in the movie that contains the specified identifier. *(deprecated)*
- [`tracks(withMediaType:)`](tracks(withmediatype_)~338d90.md) — Retrieves tracks in the movie that present media of the specified type. *(deprecated)*
- [`tracks(withMediaCharacteristic:)`](tracks(withmediacharacteristic_)~604357.md) — Retrieves tracks in the movie that present media of the specified characteristic. *(deprecated)*
