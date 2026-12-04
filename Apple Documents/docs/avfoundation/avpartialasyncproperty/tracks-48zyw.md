---
title: "tracks"
path: /documentation/avfoundation/avpartialasyncproperty/tracks-48zyw
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/tracks-48zyw
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# tracks

*Type Property*

The tracks of media that an asset contains.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var tracks: AVAsyncProperty<Root, [AVAssetTrack]> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading tracks

- [`loadTrack(withTrackID:completionHandler:)`](../avasset/loadtrack(withtrackid_completionhandler_)~23e90d.md) — Loads a track that contains the specified identifier.
- [`loadTracks(withMediaType:completionHandler:)`](../avasset/loadtracks(withmediatype_completionhandler_)~81905a.md) — Loads tracks that contain media of a specified type.
- [`loadTracks(withMediaCharacteristic:completionHandler:)`](../avasset/loadtracks(withmediacharacteristic_completionhandler_)~507fa0.md) — Loads tracks that contain media of a specified characteristic.
- [`findUnusedTrackID(completionHandler:)`](../avasset/findunusedtrackid(completionhandler_)~e09cc2.md) — Loads an identifier that no other track in the asset uses.
