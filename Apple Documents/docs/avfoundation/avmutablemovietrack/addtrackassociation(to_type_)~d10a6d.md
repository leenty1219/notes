---
title: "addTrackAssociation(to:type:)"
path: /documentation/avfoundation/avmutablemovietrack/addtrackassociation(to:type:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/addtrackassociation(to:type:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+"
---

# addTrackAssociation(to:type:)

*Instance Method*

Creates a specific type of track association between two tracks.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 6.0+

```swift
func addTrackAssociation(to movieTrack: AVMovieTrack, type trackAssociationType: AVAssetTrack.AssociationType)
```

## Parameters

- `movieTrack`: The AVMovieTrack object to be associated with the receiver.
- `trackAssociationType`: The type of track association to add between the receiver and the specified movie track.

## See Also

### Managing track associations

- [`availableTrackAssociationTypes`](availabletrackassociationtypes.md) — An array of association types that the track uses to associate with other tracks.
- [`associatedTracks(ofType:)`](associatedtracks(oftype_)~a83fb3.md) — Returns an array of associated tracks that have the specified association type.
- [`removeTrackAssociation(to:type:)`](removetrackassociation(to_type_)~e3d321.md) — Removes a specific type of track association between two tracks.
