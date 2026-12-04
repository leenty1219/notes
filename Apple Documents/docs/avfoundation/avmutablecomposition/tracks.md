---
title: "tracks"
path: /documentation/avfoundation/avmutablecomposition/tracks
url: https://developer.apple.com/documentation/avfoundation/avmutablecomposition/tracks
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# tracks

*Instance Property*

The tracks that a composition contains.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var tracks: [AVMutableCompositionTrack] { get }
```

## Discussion

In a mutable composition, the tracks are instances of [`AVMutableCompositionTrack`](../avmutablecompositiontrack.md), whereas in [`AVComposition`](../avcomposition.md) the tracks are instances of [`AVCompositionTrack`](../avcompositiontrack.md).

## See Also

### Accessing tracks

- [`track(withTrackID:)`](track(withtrackid_)~8a9e8c.md) — Returns a track that contains the specified identifier.
- [`tracks(withMediaType:)`](tracks(withmediatype_)~338d90.md) — Returns tracks that contain media of a specified type.
- [`tracks(withMediaCharacteristic:)`](tracks(withmediacharacteristic_)~604357.md) — Returns tracks that contain media of a specified characteristic.
