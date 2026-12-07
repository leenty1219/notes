---
title: "preferredSize(of:)"
path: /documentation/quartzcore/calayoutmanager/preferredsize(of:)
url: https://developer.apple.com/documentation/quartzcore/calayoutmanager/preferredsize(of:)
kind: method
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS 10.5+"
---

# preferredSize(of:)

*Instance Method*

Override to customize layer size.

**Availability:** Mac Catalyst 13.1+, macOS 10.5+

```swift
optional func preferredSize(of layer: CALayer) -> CGSize
```

## See Also

### Managing Layout

- [`invalidateLayout(of:)`](invalidatelayout(of_)~2e1430.md) — Invalidates the layout of a layer so it knows to refresh its content on the next frame.
- [`layoutSublayers(of:)`](layoutsublayers(of_)~597f73.md) — Override to customize layout of sublayers whenever the layer needs redrawing.
