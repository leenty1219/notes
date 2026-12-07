---
title: "addTrackAssociation(to:type:)"
path: /documentation/avfoundation/avmutablecompositiontrack/addtrackassociation(to:type:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecompositiontrack/addtrackassociation(to:type:)
kind: method
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# addTrackAssociation(to:type:)

*Instance Method*

Establishes a track association of a specific type between two tracks.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
func addTrackAssociation(to compositionTrack: AVCompositionTrack, type trackAssociationType: AVAssetTrack.AssociationType)
```

## Parameters

- `compositionTrack`: A composition track to associate.
- `trackAssociationType`: The type of track association to create between tracks.

## See Also

### Associating tracks

- [`removeTrackAssociation(to:type:)`](removetrackassociation(to_type_)~e3d321.md) — Removes an association from a composition track.
