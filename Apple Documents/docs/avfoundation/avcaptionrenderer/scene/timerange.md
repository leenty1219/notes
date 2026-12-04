---
title: "timeRange"
path: /documentation/avfoundation/avcaptionrenderer/scene/timerange
url: https://developer.apple.com/documentation/avfoundation/avcaptionrenderer/scene/timerange
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# timeRange

*Instance Property*

The time range during which the system doesn’t modify the scene.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var timeRange: CMTimeRange { get }
```

## See Also

### Inspecting the scene

- [`hasActiveCaptions`](hasactivecaptions.md) — A Boolean value that indicates whether the scene contains one or more active captions.
- [`needsPeriodicRefresh`](needsperiodicrefresh.md) — A Boolean value that indicates whether the scene requires redrawing while your app progresses through the content.
