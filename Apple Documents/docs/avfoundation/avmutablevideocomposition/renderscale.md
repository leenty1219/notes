---
title: "renderScale"
path: /documentation/avfoundation/avmutablevideocomposition/renderscale
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/renderscale
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.14+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# renderScale

*Instance Property*

The scale at which the video composition should render.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.14+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
var renderScale: Float { get set }
```

## Discussion

May only be other than `1.0` for a video composition set on an [`AVPlayerItem`](../avplayeritem.md).

## See Also

### Configuring video composition properties

- [`frameDuration`](frameduration.md) — A time interval for which the video composition should render composed video frames. *(deprecated)*
- [`renderSize`](rendersize.md) — The size at which the video composition should render. *(deprecated)*
- [`animationTool`](animationtool.md) — A video composition tool to use with Core Animation in offline rendering. *(deprecated)*
