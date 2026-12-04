---
title: "nonRectilinearProjection"
path: /documentation/avfoundation/avassetplaybackconfigurationoption/nonrectilinearprojection
url: https://developer.apple.com/documentation/avfoundation/avassetplaybackconfigurationoption/nonrectilinearprojection
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# nonRectilinearProjection

*Type Property*

Indicates whether the asset calls for the use of a non-rectilinear projection for rendering video.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
static let nonRectilinearProjection: AVAssetPlaybackConfigurationOption
```

## Discussion

Clients may use this property to determine whether to configure a non-rectilinear projection when displaying video.

## See Also

### Configuration options

- [`stereoVideo`](stereovideo.md) — An option that indicates whether the asset can render as stereo video.
- [`stereoMultiviewVideo`](stereomultiviewvideo.md) — An option that indicates whether the asset is in a multiview compression format and can render as stereo video.
- [`spatialVideo`](spatialvideo.md) — An option that indicates whether the asset can render as spatial video.
- [`appleImmersiveVideo`](appleimmersivevideo.md) — Indicates whether the asset is Apple Immersive Video.
