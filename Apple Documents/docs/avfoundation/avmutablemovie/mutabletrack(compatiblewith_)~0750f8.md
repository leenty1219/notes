---
title: "mutableTrack(compatibleWith:)"
path: /documentation/avfoundation/avmutablemovie/mutabletrack(compatiblewith:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/mutabletrack(compatiblewith:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# mutableTrack(compatibleWith:)

*Instance Method*

Provides a reference to a track from a mutable movie into which you can insert any time range.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func mutableTrack(compatibleWith track: AVAssetTrack) -> AVMutableMovieTrack?
```

## Parameters

- `track`: The [`AVAssetTrack`](../avassettrack.md) containing the desired time range.

## Return Value

An [`AVMutableMovieTrack`](../avmutablemovietrack.md) object that can accommodate the time range insertion. Returns nil when no track is available.

## Discussion

Keep the number of tracks in a movie to a minimum, corresponding to the number of tracks for which media data must be presented in parallel. If media data of the same type is presented serially, even from multiple assets, a single track of that media type should be used. This method can help the client to identify an existing target track for an insertion.

## See Also

### Managing tracks

- [`addMutableTrack(withMediaType:copySettingsFrom:options:)`](addmutabletrack(withmediatype_copysettingsfrom_options_)~b0dda6.md) — Adds an empty track to the target movie.
- [`addMutableTracksCopyingSettings(from:options:)`](addmutabletrackscopyingsettings(from_options_)~eac4f2.md) — Adds one or more empty tracks to the target movie and copies the track settings from the source tracks.
- [`removeTrack(_:)`](removetrack(__)~a718e4.md) — Removes the specified track from the target movie.
