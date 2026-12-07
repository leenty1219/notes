---
title: "nextDrawable()"
path: /documentation/quartzcore/cametallayer/nextdrawable()
url: https://developer.apple.com/documentation/quartzcore/cametallayer/nextdrawable()
kind: method
module: Core Animation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# nextDrawable()

*Instance Method*

Waits until a Metal drawable is available, and then returns it.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
func nextDrawable() -> (any CAMetalDrawable)?
```

## Return Value

A Metal drawable. Use the drawable’s [`texture`](../cametaldrawable/texture.md) property to configure a [`MTLRenderPipelineColorAttachmentDescriptor`](../../metal/mtlrenderpipelinecolorattachmentdescriptor.md) object for rendering to the layer.

## Discussion

A [`CAMetalLayer`](../cametallayer.md) object maintains an internal pool of textures for displaying layer content, each wrapped in a [`CAMetalDrawable`](../cametaldrawable.md) object. Use this method to retrieve the next available drawable from the pool. If all drawables are in use, the layer waits up to one second for one to become available, after which it returns `nil`. The [`allowsNextDrawableTimeout`](allowsnextdrawabletimeout.md) property affects this behavior.

This method returns `nil` if the layer’s [`pixelFormat`](pixelformat.md) or other properties are invalid.

## See Also

### Obtaining a Metal Drawable

- [`maximumDrawableCount`](maximumdrawablecount.md) — The number of Metal drawables in the resource pool managed by Core Animation.
- [`allowsNextDrawableTimeout`](allowsnextdrawabletimeout.md) — A Boolean value that determines whether requests for a new buffer expire if the system can’t satisfy them.
