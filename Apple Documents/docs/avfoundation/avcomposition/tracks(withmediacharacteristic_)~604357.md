---
title: "tracks(withMediaCharacteristic:)"
path: /documentation/avfoundation/avcomposition/tracks(withmediacharacteristic:)
url: https://developer.apple.com/documentation/avfoundation/avcomposition/tracks(withmediacharacteristic:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# tracks(withMediaCharacteristic:)

*Instance Method*

Returns tracks that contain media of a specified characteristic.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func tracks(withMediaCharacteristic mediaCharacteristic: AVMediaCharacteristic) -> [AVCompositionTrack]
```

## Parameters

- `mediaCharacteristic`: The media characteristic of the tracks to return.

## Return Value

An array of tracks, which is empty if no tracks with the media characteristic exist.

## Discussion

Apple discourages using this method in iOS 15, tvOS 15, macOS 12, and watchOS 8 or later. Load tracks asynchronously using [`loadTracks(withMediaCharacteristic:completionHandler:)`](loadtracks(withmediacharacteristic_completionhandler_)~507fa0.md) instead.

## See Also

### Accessing tracks

- [`tracks`](tracks.md) — The tracks that a composition contains.
- [`track(withTrackID:)`](track(withtrackid_)~8a9e8c.md) — Returns a track that contains the specified identifier.
- [`tracks(withMediaType:)`](tracks(withmediatype_)~338d90.md) — Returns tracks that contain media of a specified type.
- [`unusedTrackID()`](unusedtrackid().md) — Returns an identifier that no other tracks in the asset use.
