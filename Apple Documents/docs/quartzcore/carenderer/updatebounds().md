---
title: "updateBounds()"
path: /documentation/quartzcore/carenderer/updatebounds()
url: https://developer.apple.com/documentation/quartzcore/carenderer/updatebounds()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# updateBounds()

*Instance Method*

Returns the bounds of the update region that contains all pixels that will be rendered by the current frame.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func updateBounds() -> CGRect
```

## Return Value

The bounds of the update region..

## Discussion

Initially `updateBounds` will include all differences between the current frame and the previously rendered frame.

## See Also

### Rendering a Frame

- [`beginFrame(atTime:timeStamp:)`](beginframe(attime_timestamp_)~df8c39.md) — Begin rendering a frame at the specified time.
- [`addUpdate(_:)`](addupdate(__)~03581c.md) — Adds the rectangle to the update region of the current frame.
- [`render()`](render().md) — Render the update region of the current frame to the target context.
- [`nextFrameTime()`](nextframetime().md) — Returns the time at which the next update should happen.
- [`endFrame()`](endframe().md) — Release any data associated with the current frame.
