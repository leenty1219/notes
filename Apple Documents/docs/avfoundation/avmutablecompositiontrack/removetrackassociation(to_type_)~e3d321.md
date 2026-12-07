---
title: "removeTrackAssociation(to:type:)"
path: /documentation/avfoundation/avmutablecompositiontrack/removetrackassociation(to:type:)
url: https://developer.apple.com/documentation/avfoundation/avmutablecompositiontrack/removetrackassociation(to:type:)
kind: method
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# removeTrackAssociation(to:type:)

*Instance Method*

Removes an association from a composition track.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
func removeTrackAssociation(to compositionTrack: AVCompositionTrack, type trackAssociationType: AVAssetTrack.AssociationType)
```

## Parameters

- `compositionTrack`: A composition track to remove the association from.
- `trackAssociationType`: The type of track association to remove.

## See Also

### Associating tracks

- [`addTrackAssociation(to:type:)`](addtrackassociation(to_type_)~d10a6d.md) — Establishes a track association of a specific type between two tracks.
