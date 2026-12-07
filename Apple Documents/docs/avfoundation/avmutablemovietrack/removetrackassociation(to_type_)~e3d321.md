---
title: "removeTrackAssociation(to:type:)"
path: /documentation/avfoundation/avmutablemovietrack/removetrackassociation(to:type:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/removetrackassociation(to:type:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# removeTrackAssociation(to:type:)

*Instance Method*

Removes a specific type of track association between two tracks.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func removeTrackAssociation(to movieTrack: AVMovieTrack, type trackAssociationType: AVAssetTrack.AssociationType)
```

## Parameters

- `movieTrack`: The AVMovieTrack object that is associated with the receiver.
- `trackAssociationType`: The type of track association to remove between the receiver and the specified movie track.

## See Also

### Managing track associations

- [`availableTrackAssociationTypes`](availabletrackassociationtypes.md) — An array of association types that the track uses to associate with other tracks.
- [`associatedTracks(ofType:)`](associatedtracks(oftype_)~a83fb3.md) — Returns an array of associated tracks that have the specified association type.
- [`addTrackAssociation(to:type:)`](addtrackassociation(to_type_)~d10a6d.md) — Creates a specific type of track association between two tracks.
