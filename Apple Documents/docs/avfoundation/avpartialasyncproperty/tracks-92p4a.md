---
title: "tracks"
path: /documentation/avfoundation/avpartialasyncproperty/tracks-92p4a
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/tracks-92p4a
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# tracks

*Type Property*

The tracks that a composition contains.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var tracks: AVAsyncProperty<Root, [AVMutableCompositionTrack]> { get }
```

## See Also

### Loading tracks

- [`loadTrack(withTrackID:completionHandler:)`](../avmutablecomposition/loadtrack(withtrackid_completionhandler_)~23e90d.md) — Loads a track that contains the specified identifier.
- [`loadTracks(withMediaType:completionHandler:)`](../avmutablecomposition/loadtracks(withmediatype_completionhandler_)~81905a.md) — Loads tracks that contain media of a specified type.
- [`loadTracks(withMediaCharacteristic:completionHandler:)`](../avmutablecomposition/loadtracks(withmediacharacteristic_completionhandler_)~507fa0.md) — Loads tracks that contain media of a specified characteristic.
