---
title: "track(withTrackID:)"
path: /documentation/avfoundation/avcomposition/track(withtrackid:)
url: https://developer.apple.com/documentation/avfoundation/avcomposition/track(withtrackid:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# track(withTrackID:)

*Instance Method*

Returns a track that contains the specified identifier.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func track(withTrackID trackID: CMPersistentTrackID) -> AVCompositionTrack?
```

## Parameters

- `trackID`: The identifier of the track to retrieve.

## Return Value

A composition track, or `nil` if no track with the identifier exists.

## Discussion

Apple discourages using this method in iOS 15, tvOS 15, macOS 12, and watchOS 8 or later. Load a track asynchronously using [`loadTrack(withTrackID:completionHandler:)`](loadtrack(withtrackid_completionhandler_)~23e90d.md) instead.

## See Also

### Accessing tracks

- [`tracks`](tracks.md) — The tracks that a composition contains.
- [`tracks(withMediaType:)`](tracks(withmediatype_)~338d90.md) — Returns tracks that contain media of a specified type.
- [`tracks(withMediaCharacteristic:)`](tracks(withmediacharacteristic_)~604357.md) — Returns tracks that contain media of a specified characteristic.
- [`unusedTrackID()`](unusedtrackid().md) — Returns an identifier that no other tracks in the asset use.
