---
title: "beginFrame(atTime:timeStamp:)"
path: /documentation/quartzcore/carenderer/beginframe(attime:timestamp:)
url: https://developer.apple.com/documentation/quartzcore/carenderer/beginframe(attime:timestamp:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# beginFrame(atTime:timeStamp:)

*Instance Method*

Begin rendering a frame at the specified time.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func beginFrame(atTime t: CFTimeInterval, timeStamp ts: UnsafeMutablePointer<CVTimeStamp>?)
```

## Parameters

- `t`: The layer time.
- `ts`: The display timestamp associated with timeInterval. Can be null.

## See Also

### Rendering a Frame

- [`updateBounds()`](updatebounds().md) — Returns the bounds of the update region that contains all pixels that will be rendered by the current frame.
- [`addUpdate(_:)`](addupdate(__)~03581c.md) — Adds the rectangle to the update region of the current frame.
- [`render()`](render().md) — Render the update region of the current frame to the target context.
- [`nextFrameTime()`](nextframetime().md) — Returns the time at which the next update should happen.
- [`endFrame()`](endframe().md) — Release any data associated with the current frame.
