---
title: "removeTrack(_:)"
path: /documentation/avfoundation/avmutablemovie/removetrack(_:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovie/removetrack(_:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# removeTrack(_:)

*Instance Method*

Removes the specified track from the target movie.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func removeTrack(_ track: AVMovieTrack)
```

## Parameters

- `track`: The movie to be removed.

## See Also

### Managing tracks

- [`mutableTrack(compatibleWith:)`](mutabletrack(compatiblewith_)~0750f8.md) — Provides a reference to a track from a mutable movie into which you can insert any time range.
- [`addMutableTrack(withMediaType:copySettingsFrom:options:)`](addmutabletrack(withmediatype_copysettingsfrom_options_)~b0dda6.md) — Adds an empty track to the target movie.
- [`addMutableTracksCopyingSettings(from:options:)`](addmutabletrackscopyingsettings(from_options_)~eac4f2.md) — Adds one or more empty tracks to the target movie and copies the track settings from the source tracks.
