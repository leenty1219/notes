---
title: "timedMetadataGroup"
path: /documentation/avfoundation/avmetadatacinematicvideometadataobject/timedmetadatagroup
url: https://developer.apple.com/documentation/avfoundation/avmetadatacinematicvideometadataobject/timedmetadatagroup
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# timedMetadataGroup

*Instance Property*

A timed metadata group containing the Cinematic video metadata.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
var timedMetadataGroup: AVTimedMetadataGroup? { get }
```

## Discussion

Append this group to an [`AVAssetWriterInputMetadataAdaptor`](../avassetwriterinputmetadataadaptor.md) to write the Cinematic video metadata track.
