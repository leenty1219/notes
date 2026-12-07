---
title: "addMutableTrack(withMediaType:copySettingsFrom:options:)"
path: /documentation/avfoundation/avmutablemovie/addmutabletrack(withmediatype:copysettingsfrom:options:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/addmutabletrack(withmediatype:copysettingsfrom:options:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# addMutableTrack(withMediaType:copySettingsFrom:options:)

*Instance Method*

Adds an empty track to the target movie.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func addMutableTrack(withMediaType mediaType: AVMediaType, copySettingsFrom track: AVAssetTrack?, options: [String : Any]? = nil) -> AVMutableMovieTrack?
```

## Parameters

- `mediaType`: The media type for the new track.
- `track`: An [`AVAssetTrack`](../avassettrack.md) containing the desired track settings to be transferred. Set to `nil` to create a track with default settings.
- `options`: A dictionary that contains key for specifying the movie object initialization. Currently, no keys are defined.

## Return Value

An [`AVMutableMovieTrack`](../avmutablemovietrack.md) object.

## See Also

### Managing tracks

- [`mutableTrack(compatibleWith:)`](mutabletrack(compatiblewith_)~0750f8.md) — Provides a reference to a track from a mutable movie into which you can insert any time range.
- [`addMutableTracksCopyingSettings(from:options:)`](addmutabletrackscopyingsettings(from_options_)~eac4f2.md) — Adds one or more empty tracks to the target movie and copies the track settings from the source tracks.
- [`removeTrack(_:)`](removetrack(__)~a718e4.md) — Removes the specified track from the target movie.
