---
title: "availableTrackAssociationTypes"
path: /documentation/avfoundation/avcompositiontrack/availabletrackassociationtypes
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/availabletrackassociationtypes
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# availableTrackAssociationTypes

*Instance Property*

An array of association types that the track uses to associate with other tracks.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var availableTrackAssociationTypes: [AVAssetTrack.AssociationType] { get }
```

## See Also

### Accessing track associations

- [`associatedTracks(ofType:)`](associatedtracks(oftype_)~a83fb3.md) — Returns an array of associated tracks that have the specified association type.
