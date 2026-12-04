---
title: "animationTool"
path: /documentation/avfoundation/avmutablevideocomposition/animationtool
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/animationtool
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# animationTool

*Instance Property*

A video composition tool to use with Core Animation in offline rendering.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
var animationTool: AVVideoCompositionCoreAnimationTool? { get set }
```

## Discussion

This attribute may be `nil`. Set an animation tool if you are using the composition in conjunction with [`AVAssetExportSession`](../avassetexportsession.md) for offline rendering, rather than with [`AVPlayer`](../avplayer.md).

## See Also

### Configuring video composition properties

- [`frameDuration`](frameduration.md) — A time interval for which the video composition should render composed video frames. *(deprecated)*
- [`renderSize`](rendersize.md) — The size at which the video composition should render. *(deprecated)*
- [`renderScale`](renderscale.md) — The scale at which the video composition should render. *(deprecated)*
