---
title: "prepareRender(_:from:to:at:)"
path: /documentation/coreimage/cicontext/preparerender(_:from:to:at:)
url: https://developer.apple.com/documentation/coreimage/cicontext/preparerender(_:from:to:at:)
kind: method
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# prepareRender(_:from:to:at:)

*Instance Method*

An optional call to warm up a [`CIContext`](../cicontext.md) so that subsequent calls to render with the same arguments run more efficiently.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
func prepareRender(_ image: CIImage, from fromRect: CGRect, to destination: CIRenderDestination, at atPoint: CGPoint) throws
```

## Parameters

- `image`: [`CIImage`](../ciimage.md) to prepare to render.
- `fromRect`: A [`CGRect`](../../corefoundation/cgrect.md) defining the region to render.
- `destination`: The [`CIRenderDestination`](../cirenderdestination.md) to which you are preparing to render.
- `atPoint`: The [`CGPoint`](../../corefoundation/cgpoint.md) at which you are preparing to render.

## Discussion

By making this call, the Core Image framework ensures that any needed kernels are compiled, and any intermediate buffers are allocated and marked volatile up front.

## See Also

### Customizing Render Destination

- [`startTask(toClear:)`](starttask(toclear_)~a67f7b.md) — Fills the entire destination with black or clear depending on its [`alphaMode`](../cirenderdestination/alphamode.md).
- [`startTask(toRender:from:to:at:)`](starttask(torender_from_to_at_)~2d92bc.md) — Renders a portion of an image to a point in the destination.
- [`startTask(toRender:to:)`](starttask(torender_to_)~758001.md) — Renders an image to a destination so that point (0, 0) of the image maps to point (0, 0) of the destination.
