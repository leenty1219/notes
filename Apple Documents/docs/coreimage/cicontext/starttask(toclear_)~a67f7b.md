---
title: "startTask(toClear:)"
path: /documentation/coreimage/cicontext/starttask(toclear:)
url: https://developer.apple.com/documentation/coreimage/cicontext/starttask(toclear:)
kind: method
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# startTask(toClear:)

*Instance Method*

Fills the entire destination with black or clear depending on its [`alphaMode`](../cirenderdestination/alphamode.md).

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
func startTask(toClear destination: CIRenderDestination) throws -> CIRenderTask
```

## Parameters

- `destination`: The [`CIRenderDestination`](../cirenderdestination.md) to clear.

## Return Value

The asynchronous [`CIRenderTask`](../cirendertask.md) for clearing the destination.

## Discussion

If the destination’s [`alphaMode`](../cirenderdestination/alphamode.md) is [`CIRenderDestinationAlphaMode.none`](../cirenderdestinationalphamode/none.md), this command fills the entire destination with black `(0, 0, 0, 1)`.

If the destination’s [`alphaMode`](../cirenderdestination/alphamode.md) is [`CIRenderDestinationAlphaMode.premultiplied`](../cirenderdestinationalphamode/premultiplied.md) or [`CIRenderDestinationAlphaMode.unpremultiplied`](../cirenderdestinationalphamode/unpremultiplied.md), this command fills the entire destination with clear `(0, 0, 0, 0)`.

## See Also

### Customizing Render Destination

- [`prepareRender(_:from:to:at:)`](preparerender(__from_to_at_)~166788.md) — An optional call to warm up a [`CIContext`](../cicontext.md) so that subsequent calls to render with the same arguments run more efficiently.
- [`startTask(toRender:from:to:at:)`](starttask(torender_from_to_at_)~2d92bc.md) — Renders a portion of an image to a point in the destination.
- [`startTask(toRender:to:)`](starttask(torender_to_)~758001.md) — Renders an image to a destination so that point (0, 0) of the image maps to point (0, 0) of the destination.
