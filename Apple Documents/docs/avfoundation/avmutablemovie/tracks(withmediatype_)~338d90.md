---
title: "tracks(withMediaType:)"
path: /documentation/avfoundation/avmutablemovie/tracks(withmediatype:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/tracks(withmediatype:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# tracks(withMediaType:)

*Instance Method*

Retrieves tracks in the movie that present media of the specified type.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func tracks(withMediaType mediaType: AVMediaType) -> [AVMutableMovieTrack]
```

## Parameters

- `mediaType`: The media type of the tracks to return.

## Return Value

An array of tracks, which is empty if there are no tracks with the media type.

## Discussion

Apple discourages using this method in iOS 15, tvOS 15, macOS 12, and watchOS 8 or later. Load tracks asynchronously using [`loadTracks(withMediaType:completionHandler:)`](loadtracks(withmediatype_completionhandler_)~81905a.md) instead.

## See Also

### Accessing tracks

- [`tracks`](tracks.md) — The tracks that a movie contains.
- [`track(withTrackID:)`](track(withtrackid_)~8a9e8c.md) — Retrieves a track in the movie that contains the specified identifier.
- [`tracks(withMediaCharacteristic:)`](tracks(withmediacharacteristic_)~604357.md) — Retrieve tracks in the movie that present media of the specified characteristic.
- [`unusedTrackID()`](unusedtrackid().md) — Returns an identifier that no other tracks in the asset use.
