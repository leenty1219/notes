---
title: "hasActiveCaptions"
path: /documentation/avfoundation/avcaptionrenderer/scene/hasactivecaptions
url: https://developer.apple.com/documentation/avfoundation/avcaptionrenderer/scene/hasactivecaptions
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# hasActiveCaptions

*Instance Property*

A Boolean value that indicates whether the scene contains one or more active captions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
var hasActiveCaptions: Bool { get }
```

## Discussion

Knowing when the renderer has active captions can be useful to scrub to times where captions are present, or skip scenes where no captions exist.

> **Important**
>
>  Don’t use this property value to restrict drawing. Instead, draw an empty fill in [`render(in:for:)`](../render(in_for_)~e4b164.md) when there aren’t active captions to render.

## See Also

### Inspecting the scene

- [`timeRange`](timerange.md) — The time range during which the system doesn’t modify the scene.
- [`needsPeriodicRefresh`](needsperiodicrefresh.md) — A Boolean value that indicates whether the scene requires redrawing while your app progresses through the content.
