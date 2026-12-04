---
title: "renderSize"
path: /documentation/avfoundation/avvideocomposition/rendersize
url: https://developer.apple.com/documentation/avfoundation/avvideocomposition/rendersize
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# renderSize

*Instance Property*

The size at which the video composition should render.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var renderSize: CGSize { get }
```

## See Also

### Inspecting the video composition

- [`renderScale`](renderscale.md) — The scale at which the video composition should render.
- [`frameDuration`](frameduration.md) — A time interval for which the video composition should render composed video frames.
- [`animationTool`](animationtool.md) — A video composition tool to use with Core Animation in offline rendering.
- [`colorPrimaries`](colorprimaries.md) — The color primaries used for video composition.
- [`colorTransferFunction`](colortransferfunction.md) — The transfer function used for video composition.
- [`colorYCbCrMatrix`](colorycbcrmatrix.md) — The YCbCr matrix used for video composition.
- [`customVideoCompositorClass`](customvideocompositorclass.md) — A custom compositor class to use.
- [`outputBufferDescription`](outputbufferdescription-3ayt8.md) — The output buffers of the video composition can be specified with the outputBufferDescription. The value is an array of an array of CMTag objects that describes the output buffers.
- [`spatialVideoConfigurations`](spatialvideoconfigurations-80iab.md) — Indicates the spatial configurations that are available to associate with the output of the video composition.
- [`AVSpatialVideoConfiguration`](../avspatialvideoconfiguration-swift.struct.md)
