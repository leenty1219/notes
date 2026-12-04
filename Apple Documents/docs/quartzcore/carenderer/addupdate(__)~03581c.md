---
title: "addUpdate(_:)"
path: /documentation/quartzcore/carenderer/addupdate(_:)
url: https://developer.apple.com/documentation/quartzcore/carenderer/addupdate(_:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# addUpdate(_:)

*Instance Method*

Adds the rectangle to the update region of the current frame.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func addUpdate(_ r: CGRect)
```

## Parameters

- `r`: A rectangle defining the region to be added to the update region.

## See Also

### Rendering a Frame

- [`beginFrame(atTime:timeStamp:)`](beginframe(attime_timestamp_)~df8c39.md) — Begin rendering a frame at the specified time.
- [`updateBounds()`](updatebounds().md) — Returns the bounds of the update region that contains all pixels that will be rendered by the current frame.
- [`render()`](render().md) — Render the update region of the current frame to the target context.
- [`nextFrameTime()`](nextframetime().md) — Returns the time at which the next update should happen.
- [`endFrame()`](endframe().md) — Release any data associated with the current frame.
