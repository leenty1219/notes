---
title: "spatialVideo"
path: /documentation/avfoundation/avassetplaybackconfigurationoption/spatialvideo
url: https://developer.apple.com/documentation/avfoundation/avassetplaybackconfigurationoption/spatialvideo
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# spatialVideo

*Type Property*

An option that indicates whether the asset can render as spatial video.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
static let spatialVideo: AVAssetPlaybackConfigurationOption
```

## Discussion

Apps may use this property to determine whether to configure spatial video rendering.

## See Also

### Configuration options

- [`stereoVideo`](stereovideo.md) — An option that indicates whether the asset can render as stereo video.
- [`stereoMultiviewVideo`](stereomultiviewvideo.md) — An option that indicates whether the asset is in a multiview compression format and can render as stereo video.
- [`appleImmersiveVideo`](appleimmersivevideo.md) — Indicates whether the asset is Apple Immersive Video.
- [`nonRectilinearProjection`](nonrectilinearprojection.md) — Indicates whether the asset calls for the use of a non-rectilinear projection for rendering video.
