---
title: "cinematicVideoMetadataFormatDescription"
path: /documentation/avfoundation/avmetadatacinematicvideometadataobject/cinematicvideometadataformatdescription
url: https://developer.apple.com/documentation/avfoundation/avmetadatacinematicvideometadataobject/cinematicvideometadataformatdescription
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# cinematicVideoMetadataFormatDescription

*Type Property*

The format description for Cinematic video timed metadata sample buffers.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
class var cinematicVideoMetadataFormatDescription: CMFormatDescription? { get }
```

## Discussion

Use this format description when creating your [`AVAssetWriterInput`](../avassetwriterinput.md) for the Cinematic video timed metadata track.
