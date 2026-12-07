---
title: "availableTrackAssociationTypes"
path: /documentation/avfoundation/avmutablemovietrack/availabletrackassociationtypes
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/availabletrackassociationtypes
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 1.0+"
---

# availableTrackAssociationTypes

*Instance Property*

An array of association types that the track uses to associate with other tracks.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 1.0+

```swift
var availableTrackAssociationTypes: [AVAssetTrack.AssociationType] { get }
```

## See Also

### Managing track associations

- [`associatedTracks(ofType:)`](associatedtracks(oftype_)~a83fb3.md) — Returns an array of associated tracks that have the specified association type.
- [`addTrackAssociation(to:type:)`](addtrackassociation(to_type_)~d10a6d.md) — Creates a specific type of track association between two tracks.
- [`removeTrackAssociation(to:type:)`](removetrackassociation(to_type_)~e3d321.md) — Removes a specific type of track association between two tracks.
