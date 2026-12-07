---
title: "stereoMultiviewVideo"
path: /documentation/avfoundation/avassetplaybackconfigurationoption/stereomultiviewvideo
url: https://developer.apple.com/documentation/avfoundation/avassetplaybackconfigurationoption/stereomultiviewvideo
kind: property
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# stereoMultiviewVideo

*Type Property*

An option that indicates whether the asset is in a multiview compression format and can render as stereo video.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static let stereoMultiviewVideo: AVAssetPlaybackConfigurationOption
```

## Discussion

Apps may use this property to determine whether to configure stereo video rendering.

## See Also

### Configuration options

- [`stereoVideo`](stereovideo.md) — An option that indicates whether the asset can render as stereo video.
- [`spatialVideo`](spatialvideo.md) — An option that indicates whether the asset can render as spatial video.
- [`appleImmersiveVideo`](appleimmersivevideo.md) — Indicates whether the asset is Apple Immersive Video.
- [`nonRectilinearProjection`](nonrectilinearprojection.md) — Indicates whether the asset calls for the use of a non-rectilinear projection for rendering video.
