---
title: "tracks(withMediaType:)"
path: /documentation/avfoundation/avcomposition/tracks(withmediatype:)
url: https://developer.apple.com/documentation/avfoundation/avcomposition/tracks(withmediatype:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# tracks(withMediaType:)

*Instance Method*

Returns tracks that contain media of a specified type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func tracks(withMediaType mediaType: AVMediaType) -> [AVCompositionTrack]
```

## Parameters

- `mediaType`: The media type of the tracks to return.

## Return Value

An array of tracks, which is empty if no tracks with the media type exist.

## Discussion

Apple discourages using this method in iOS 15, tvOS 15, macOS 12, and watchOS 8 or later. Load tracks asynchronously using [`loadTracks(withMediaType:completionHandler:)`](loadtracks(withmediatype_completionhandler_)~81905a.md) instead.

## See Also

### Accessing tracks

- [`tracks`](tracks.md) — The tracks that a composition contains.
- [`track(withTrackID:)`](track(withtrackid_)~8a9e8c.md) — Returns a track that contains the specified identifier.
- [`tracks(withMediaCharacteristic:)`](tracks(withmediacharacteristic_)~604357.md) — Returns tracks that contain media of a specified characteristic.
- [`unusedTrackID()`](unusedtrackid().md) — Returns an identifier that no other tracks in the asset use.
