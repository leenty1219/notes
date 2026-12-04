---
title: "track(withTrackID:)"
path: /documentation/avfoundation/avmutablecomposition/track(withtrackid:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecomposition/track(withtrackid:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# track(withTrackID:)

*Instance Method*

Returns a track that contains the specified identifier.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func track(withTrackID trackID: CMPersistentTrackID) -> AVMutableCompositionTrack?
```

## Parameters

- `trackID`: The persistent track identifier.

## Return Value

A composition track or `nil` if no track is available.

## Discussion

Apple discourages using this method. Load a track asynchronously using [`loadTrack(withTrackID:completionHandler:)`](loadtrack(withtrackid_completionhandler_)~23e90d.md) instead.

## See Also

### Accessing tracks

- [`tracks`](tracks.md) — The tracks that a composition contains.
- [`tracks(withMediaType:)`](tracks(withmediatype_)~338d90.md) — Returns tracks that contain media of a specified type.
- [`tracks(withMediaCharacteristic:)`](tracks(withmediacharacteristic_)~604357.md) — Returns tracks that contain media of a specified characteristic.
