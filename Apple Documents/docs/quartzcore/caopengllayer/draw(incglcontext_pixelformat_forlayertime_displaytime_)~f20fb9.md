---
title: "draw(inCGLContext:pixelFormat:forLayerTime:displayTime:)"
path: /documentation/quartzcore/caopengllayer/draw(incglcontext:pixelformat:forlayertime:displaytime:)
url: https://developer.apple.com/documentation/quartzcore/caopengllayer/draw(incglcontext:pixelformat:forlayertime:displaytime:)
kind: method
module: Core Animation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)"
---

# draw(inCGLContext:pixelFormat:forLayerTime:displayTime:)

*Instance Method*

Draws the OpenGL content for the specified time.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.14)

```swift
func draw(inCGLContext ctx: CGLContextObj, pixelFormat pf: CGLPixelFormatObj, forLayerTime t: CFTimeInterval, displayTime ts: UnsafePointer<CVTimeStamp>?)
```

## Parameters

- `ctx`: The rendering context in to which the OpenGL content should be rendered.
- `pf`: The pixel format used when the `glContext` was created.
- `t`: The current layer time.
- `ts`: The display timestamp associated with `timeInterval`. Can be `null`.

## Discussion

This method is called when a new frame needs to be generated for the layer time specified by `timeInterval`. The viewport of `glContext` is set correctly for the size of the layer. No other state is defined. If the method enables OpenGL features, it should disable them before returning.

The default implementation of the method flushes the context.

## See Also

### Drawing Layer Content

- [`isAsynchronous`](isasynchronous.md) — Determines when the contents of the layer are updated. *(deprecated)*
- [`canDraw(inCGLContext:pixelFormat:forLayerTime:displayTime:)`](candraw(incglcontext_pixelformat_forlayertime_displaytime_)~181c94.md) — Returns whether the receiver should draw OpenGL content for the specified time. *(deprecated)*
