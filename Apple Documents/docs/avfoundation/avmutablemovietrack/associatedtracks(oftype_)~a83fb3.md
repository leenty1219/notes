---
title: "associatedTracks(ofType:)"
path: /documentation/avfoundation/avmutablemovietrack/associatedtracks(oftype:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/associatedtracks(oftype:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 1.0+"
---

# associatedTracks(ofType:)

*Instance Method*

Returns an array of associated tracks that have the specified association type.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 1.0+

```swift
func associatedTracks(ofType trackAssociationType: AVAssetTrack.AssociationType) -> [AVAssetTrack]
```

## Parameters

- `trackAssociationType`: The requested track association type.

## Return Value

An array of tracks matching the specified track association type, or an empty array if none are found.

## Discussion

Apple discourages using this method in iOS 15, tvOS 15, macOS 12, and watchOS 8 or later. Load associated tracks asynchronously using [`loadAssociatedTracks(ofType:completionHandler:)`](../avassettrack/loadassociatedtracks(oftype_completionhandler_)~15edd0.md) instead.

You can call this method without blocking the current thread after you’ve loaded the [`availableTrackAssociationTypes`](../avassettrack/availabletrackassociationtypes.md) property.

## See Also

### Managing track associations

- [`availableTrackAssociationTypes`](availabletrackassociationtypes.md) — An array of association types that the track uses to associate with other tracks.
- [`addTrackAssociation(to:type:)`](addtrackassociation(to_type_)~d10a6d.md) — Creates a specific type of track association between two tracks.
- [`removeTrackAssociation(to:type:)`](removetrackassociation(to_type_)~e3d321.md) — Removes a specific type of track association between two tracks.
