---
title: "videoTracks"
path: /documentation/avfoundation/avassetreadervideocompositionoutput/videotracks
url: https://developer.apple.com/documentation/avfoundation/avassetreadervideocompositionoutput/videotracks
kind: property
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# videoTracks

*Instance Property*

The tracks from which the output reads the composited video.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var videoTracks: [AVAssetTrack] { get }
```

## Discussion

The array contains [`AVAssetTrack`](../avassettrack.md) objects owned by the target asset reader’s asset.

## See Also

### Inspecting an output

- [`videoSettings`](videosettings.md) — The video settings that the output uses.
