---
title: "invalidateLayout(of:)"
path: /documentation/quartzcore/calayoutmanager/invalidatelayout(of:)
url: https://developer.apple.com/documentation/quartzcore/calayoutmanager/invalidatelayout(of:)
kind: method
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS 10.5+"
---

# invalidateLayout(of:)

*Instance Method*

Invalidates the layout of a layer so it knows to refresh its content on the next frame.

**Availability:** Mac Catalyst 13.1+, macOS 10.5+

```swift
optional func invalidateLayout(of layer: CALayer)
```

## See Also

### Managing Layout

- [`layoutSublayers(of:)`](layoutsublayers(of_)~597f73.md) — Override to customize layout of sublayers whenever the layer needs redrawing.
- [`preferredSize(of:)`](preferredsize(of_)~c897e9.md) — Override to customize layer size.
