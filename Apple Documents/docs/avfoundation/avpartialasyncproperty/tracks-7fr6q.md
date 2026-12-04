---
title: "tracks"
path: /documentation/avfoundation/avpartialasyncproperty/tracks-7fr6q
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/tracks-7fr6q
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+"
---

# tracks

*Type Property*

The tracks that a movie contains.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var tracks: AVAsyncProperty<Root, [AVFragmentedMovieTrack]> { get }
```

## See Also

### Loading tracks

- [`loadTrack(withTrackID:completionHandler:)`](../avfragmentedmovie/loadtrack(withtrackid_completionhandler_)~23e90d.md) — Loads a track that contains the specified identifier.
- [`loadTracks(withMediaType:completionHandler:)`](../avfragmentedmovie/loadtracks(withmediatype_completionhandler_)~81905a.md) — Loads tracks that contain media of a specified type.
- [`loadTracks(withMediaCharacteristic:completionHandler:)`](../avfragmentedmovie/loadtracks(withmediacharacteristic_completionhandler_)~507fa0.md) — Loads tracks that contain media of a specified characteristic.
