---
title: "startTask(toRender:to:)"
path: /documentation/coreimage/cicontext/starttask(torender:to:)
url: https://developer.apple.com/documentation/coreimage/cicontext/starttask(torender:to:)
kind: method
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# startTask(toRender:to:)

*Instance Method*

Renders an image to a destination so that point (0, 0) of the image maps to point (0, 0) of the destination.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
func startTask(toRender image: CIImage, to destination: CIRenderDestination) throws -> CIRenderTask
```

## Parameters

- `image`: [`CIImage`](../ciimage.md) to prepare to render.
- `destination`: The [`CIRenderDestination`](../cirenderdestination.md) to which to render.

## Return Value

The asynchronous [`CIRenderTask`](../cirendertask.md) to render the image to the specified destination.

## See Also

### Customizing Render Destination

- [`prepareRender(_:from:to:at:)`](preparerender(__from_to_at_)~166788.md) — An optional call to warm up a [`CIContext`](../cicontext.md) so that subsequent calls to render with the same arguments run more efficiently.
- [`startTask(toClear:)`](starttask(toclear_)~a67f7b.md) — Fills the entire destination with black or clear depending on its [`alphaMode`](../cirenderdestination/alphamode.md).
- [`startTask(toRender:from:to:at:)`](starttask(torender_from_to_at_)~2d92bc.md) — Renders a portion of an image to a point in the destination.
