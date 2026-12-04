---
title: "preferredDisplayDynamicRange"
path: /documentation/avkit/avplayerviewcontroller/preferreddisplaydynamicrange
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/preferreddisplaydynamicrange
kind: property
module: AVKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# preferredDisplayDynamicRange

*Instance Property*

Describes how High Dynamic Range (HDR) video content renders.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
var preferredDisplayDynamicRange: AVDisplayDynamicRange { get set }
```

## Discussion

Defaults to `AVDisplayDynamicRangeAutomatic`.

> **Note**
>
> This property will only have effect if the video content supports HDR.

## See Also

### High dynamic range

- [`AVDisplayDynamicRange`](../avdisplaydynamicrange.md) — Describes how High Dynamic Range (HDR) video content renders.
