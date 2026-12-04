---
title: "tracks(withMediaType:)"
path: /documentation/avfoundation/avfragmentedmovie/tracks(withmediatype:)
url: https://developer.apple.com/documentation/avfoundation/avfragmentedmovie/tracks(withmediatype:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), watchOS 1.0+ (deprecated 9.0)"
---

# tracks(withMediaType:)

*Instance Method*

Retrieves tracks in the movie that present media of the specified type.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), watchOS 1.0+ (deprecated 9.0)

```swift
func tracks(withMediaType mediaType: AVMediaType) -> [AVFragmentedMovieTrack]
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
- [`track(withTrackID:)`](track(withtrackid_)~8a9e8c.md) — Retrieves a track in the movie that contains the specified identifier. *(deprecated)*
- [`tracks(withMediaCharacteristic:)`](tracks(withmediacharacteristic_)~604357.md) — Retrieves tracks in the movie that present media of the specified characteristic. *(deprecated)*
