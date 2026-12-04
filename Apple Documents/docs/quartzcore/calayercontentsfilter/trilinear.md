---
title: "trilinear"
path: /documentation/quartzcore/calayercontentsfilter/trilinear
url: https://developer.apple.com/documentation/quartzcore/calayercontentsfilter/trilinear
kind: property
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# trilinear

*Type Property*

Trilinear minification filter. Enables mipmap generation. Some renderers may ignore this, or impose additional restrictions, such as source images requiring power-of-two dimensions.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
static let trilinear: CALayerContentsFilter
```

## See Also

### Constants

- [`linear`](linear.md) — Linear interpolation filter.
- [`nearest`](nearest.md) — Nearest neighbor interpolation filter.
