---
title: "CAMetalDrawable"
path: /documentation/quartzcore/cametaldrawable
url: https://developer.apple.com/documentation/quartzcore/cametaldrawable
kind: protocol
module: Core Animation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CAMetalDrawable

*Protocol*

A Metal drawable associated with a Core Animation layer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CAMetalDrawable : MTLDrawable
```

## Overview

A [`CAMetalLayer`](cametallayer.md) instance owns any instance that implements this protocol. Don’t implement this protocol yourself. See the [`CAMetalLayer`](cametallayer.md) reference for information on how to request drawable objects.

## Topics

### Getting the Drawable’s Texture

- [`texture`](cametaldrawable/texture.md) — A Metal texture object that contains the drawable’s contents.

### Getting the Owning Layer

- [`layer`](cametaldrawable/layer.md) — The layer that owns this drawable object.

## Relationships

### Inherits From

- [`MTLDrawable`](../metal/mtldrawable.md) — A displayable resource that can be rendered or written to.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Metal and OpenGL

- [`CAMetalLayer`](cametallayer.md) — A Core Animation layer that Metal can render into, typically displayed onscreen.
- [`CAEAGLLayer`](caeagllayer.md) — A layer that supports drawing OpenGL content in iOS and tvOS applications. *(deprecated)*
- [`CAEDRMetadata`](caedrmetadata.md) — Metadata describing how extended dynamic range (EDR) values should be tone mapped.
- [`CAOpenGLLayer`](caopengllayer.md) — A layer that provides a layer suitable for rendering OpenGL content. *(deprecated)*
- [`CARenderer`](carenderer.md) — A layer that allows an application to render a layer tree into a Core OpenGL context.
