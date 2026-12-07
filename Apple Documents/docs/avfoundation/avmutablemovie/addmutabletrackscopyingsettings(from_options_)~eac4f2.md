---
title: "addMutableTracksCopyingSettings(from:options:)"
path: /documentation/avfoundation/avmutablemovie/addmutabletrackscopyingsettings(from:options:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/addmutabletrackscopyingsettings(from:options:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# addMutableTracksCopyingSettings(from:options:)

*Instance Method*

Adds one or more empty tracks to the target movie and copies the track settings from the source tracks.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func addMutableTracksCopyingSettings(from existingTracks: [AVAssetTrack], options: [String : Any]? = nil) -> [AVMutableMovieTrack]
```

## Parameters

- `existingTracks`: An array of asset tracks to be added.
- `options`: A dictionary that contains key for specifying the movie object initialization. Currently, no keys are defined.

## Return Value

An array of [`AVMutableMovieTrack`](../avmutablemovietrack.md) objects. The index of a track in this array is the same as the index of its source track in the `existingTracks` array.

## Discussion

Properties involving pairs of tracks,such as track references, are copied from the source tracks to the target tracks.

## See Also

### Managing tracks

- [`mutableTrack(compatibleWith:)`](mutabletrack(compatiblewith_)~0750f8.md) — Provides a reference to a track from a mutable movie into which you can insert any time range.
- [`addMutableTrack(withMediaType:copySettingsFrom:options:)`](addmutabletrack(withmediatype_copysettingsfrom_options_)~b0dda6.md) — Adds an empty track to the target movie.
- [`removeTrack(_:)`](removetrack(__)~a718e4.md) — Removes the specified track from the target movie.
