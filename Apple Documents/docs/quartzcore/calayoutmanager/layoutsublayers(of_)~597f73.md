---
title: "layoutSublayers(of:)"
path: /documentation/quartzcore/calayoutmanager/layoutsublayers(of:)
url: https://developer.apple.com/documentation/quartzcore/calayoutmanager/layoutsublayers(of:)
kind: method
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS 10.5+"
---

# layoutSublayers(of:)

*Instance Method*

Override to customize layout of sublayers whenever the layer needs redrawing.

**Availability:** Mac Catalyst 13.1+, macOS 10.5+

```swift
optional func layoutSublayers(of layer: CALayer)
```

## See Also

### Managing Layout

- [`invalidateLayout(of:)`](invalidatelayout(of_)~2e1430.md) — Invalidates the layout of a layer so it knows to refresh its content on the next frame.
- [`preferredSize(of:)`](preferredsize(of_)~c897e9.md) — Override to customize layer size.
