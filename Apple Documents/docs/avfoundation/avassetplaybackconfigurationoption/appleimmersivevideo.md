---
title: "appleImmersiveVideo"
path: /documentation/avfoundation/avassetplaybackconfigurationoption/appleimmersivevideo
url: https://developer.apple.com/documentation/avfoundation/avassetplaybackconfigurationoption/appleimmersivevideo
kind: property
module: AVFoundation
platforms: "macOS 26.0+, visionOS 26.0+"
---

# appleImmersiveVideo

*Type Property*

Indicates whether the asset is Apple Immersive Video.

**Availability:** macOS 26.0+, visionOS 26.0+

```swift
static let appleImmersiveVideo: AVAssetPlaybackConfigurationOption
```

## Discussion

Clients may use this property to switch into specific display and control modes for Apple Immersive Video playback.

## See Also

### Configuration options

- [`stereoVideo`](stereovideo.md) — An option that indicates whether the asset can render as stereo video.
- [`stereoMultiviewVideo`](stereomultiviewvideo.md) — An option that indicates whether the asset is in a multiview compression format and can render as stereo video.
- [`spatialVideo`](spatialvideo.md) — An option that indicates whether the asset can render as spatial video.
- [`nonRectilinearProjection`](nonrectilinearprojection.md) — Indicates whether the asset calls for the use of a non-rectilinear projection for rendering video.
