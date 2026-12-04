---
title: "tracks(withMediaCharacteristic:)"
path: /documentation/avfoundation/avmutablecomposition/tracks(withmediacharacteristic:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecomposition/tracks(withmediacharacteristic:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# tracks(withMediaCharacteristic:)

*Instance Method*

Returns tracks that contain media of a specified characteristic.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func tracks(withMediaCharacteristic mediaCharacteristic: AVMediaCharacteristic) -> [AVMutableCompositionTrack]
```

## Parameters

- `mediaCharacteristic`: The media characteristic of the tracks to return.

## Return Value

An array of composition tracks, which is empty if there are no matching tracks.

## Discussion

Apple discourages using this method. Load tracks asynchronously using [`loadTracks(withMediaCharacteristic:completionHandler:)`](loadtracks(withmediacharacteristic_completionhandler_)~507fa0.md) instead.

## See Also

### Accessing tracks

- [`tracks`](tracks.md) — The tracks that a composition contains.
- [`track(withTrackID:)`](track(withtrackid_)~8a9e8c.md) — Returns a track that contains the specified identifier.
- [`tracks(withMediaType:)`](tracks(withmediatype_)~338d90.md) — Returns tracks that contain media of a specified type.
