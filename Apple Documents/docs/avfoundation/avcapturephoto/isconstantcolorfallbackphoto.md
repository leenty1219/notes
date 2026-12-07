---
title: "isConstantColorFallbackPhoto"
path: /documentation/avfoundation/avcapturephoto/isconstantcolorfallbackphoto
url: https://developer.apple.com/documentation/avfoundation/avcapturephoto/isconstantcolorfallbackphoto
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# isConstantColorFallbackPhoto

*Instance Property*

A Boolean value that Indicates whether this photo is a fallback photo for a constant color capture.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
var isConstantColorFallbackPhoto: Bool { get }
```

## See Also

### Enabling constant color

- [`constantColorCenterWeightedMeanConfidenceLevel`](constantcolorcenterweightedmeanconfidencelevel.md) — A score that summarizes the overall confidence level of a constant color photo.
- [`constantColorConfidenceMap`](constantcolorconfidencemap.md) — A pixel buffer where each pixel value indicates how fully the system achieves the constant color effect in the corresponding region of the photo.
