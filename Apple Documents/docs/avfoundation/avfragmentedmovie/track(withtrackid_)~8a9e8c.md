---
title: "track(withTrackID:)"
path: /documentation/avfoundation/avfragmentedmovie/track(withtrackid:)
url: https://developer.apple.com/documentation/avfoundation/avfragmentedmovie/track(withtrackid:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), watchOS 1.0+ (deprecated 9.0)"
---

# track(withTrackID:)

*Instance Method*

Retrieves a track in the movie that contains the specified identifier.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), watchOS 1.0+ (deprecated 9.0)

```swift
func track(withTrackID trackID: CMPersistentTrackID) -> AVFragmentedMovieTrack?
```

## Parameters

- `trackID`: The persistent track identifier.

## Return Value

A movie track, or `nil` if there is no track with the identifier.

## Discussion

Apple discourages using this method in iOS 15, tvOS 15, macOS 12, and watchOS 8 or later. Load a track asynchronously using [`loadTrack(withTrackID:completionHandler:)`](loadtrack(withtrackid_completionhandler_)~23e90d.md) instead.

## See Also

### Accessing tracks

- [`tracks`](tracks.md) — The tracks that a movie contains.
- [`tracks(withMediaType:)`](tracks(withmediatype_)~338d90.md) — Retrieves tracks in the movie that present media of the specified type. *(deprecated)*
- [`tracks(withMediaCharacteristic:)`](tracks(withmediacharacteristic_)~604357.md) — Retrieves tracks in the movie that present media of the specified characteristic. *(deprecated)*
