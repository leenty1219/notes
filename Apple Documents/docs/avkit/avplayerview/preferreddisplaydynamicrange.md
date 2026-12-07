---
title: "preferredDisplayDynamicRange"
path: /documentation/avkit/avplayerview/preferreddisplaydynamicrange
url: https://developer.apple.com/documentation/avkit/avplayerview/preferreddisplaydynamicrange
kind: property
module: AVKit
platforms: "macOS 26.0+"
---

# preferredDisplayDynamicRange

*Instance Property*

Describes how High Dynamic Range (HDR) video content renders.

**Availability:** macOS 26.0+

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
