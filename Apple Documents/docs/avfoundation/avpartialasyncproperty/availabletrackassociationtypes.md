---
title: "availableTrackAssociationTypes"
path: /documentation/avfoundation/avpartialasyncproperty/availabletrackassociationtypes
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/availabletrackassociationtypes
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# availableTrackAssociationTypes

*Type Property*

An array of association types that the track uses to associate with other tracks.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var availableTrackAssociationTypes: AVAsyncProperty<Root, [AVAssetTrack.AssociationType]> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading track associations

- [`loadAssociatedTracks(ofType:completionHandler:)`](../avassettrack/loadassociatedtracks(oftype_completionhandler_)~15edd0.md) — Loads associated tracks that have the specified association type.
