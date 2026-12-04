---
title: "CAEAGLLayer"
path: /documentation/quartzcore/caeagllayer
url: https://developer.apple.com/documentation/quartzcore/caeagllayer
kind: class
module: Core Animation
platforms: "iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)"
---

# CAEAGLLayer

*Class*

A layer that supports drawing OpenGL content in iOS and tvOS applications.

**Availability:** iOS 2.0+ (deprecated 12.0), iPadOS 2.0+ (deprecated 12.0), tvOS 9.0+ (deprecated 12.0)

```swift
class CAEAGLLayer
```

## Overview

If you plan to use OpenGL for your rendering, use this class as the backing layer for your views by returning it from your view’s [`layerClass`](../uikit/uiview/layerclass.md) class method. The returned [`CAEAGLLayer`](caeagllayer.md) object is a wrapper for a Core Animation surface that is fully compatible with OpenGL ES function calls.

Prior to designating the layer’s associated view as the render target for a graphics context, you can change the rendering attributes you want using the [`drawableProperties`](../opengles/eagldrawable/drawableproperties.md) property. This property lets you configure the color format for the rendering surface and whether the surface retains its contents. For a list of keys (and corresponding values) you can include in this dictionary (along with their default values), see the [`EAGLDrawable`](../opengles/eagldrawable.md).

Because an OpenGL ES rendering surface is presented to the user using Core Animation, any effects and animations you apply to the layer affect the 3D content you render. However, for best performance, do the following:

- Set the layer’s opaque attribute to `TRUE`.
- Set the layer bounds to match the dimensions of the display.
- Make sure the layer is not transformed.
- Avoid drawing other layers on top of the `CAEAGLLayer` object. If you must draw other, non OpenGL content, you might find the performance cost acceptable if you place transparent 2D content on top of the GL content and also make sure that the OpenGL content is opaque and not transformed.
- When drawing landscape content on a portrait display, you should rotate the content yourself rather than using the `CAEAGLLayer` transform to rotate it.

## Topics

### Accessing the Layer Properties

- [`drawableProperties`](../opengles/eagldrawable/drawableproperties.md) — A dictionary of values that specify the desired characteristics of the drawable surface. *(deprecated)*
- [`presentsWithTransaction`](caeagllayer/presentswithtransaction.md) — A Boolean value that determines whether the layer presents its content using a Core Animation transaction. *(deprecated)*

## Relationships

### Inherits From

- [`CALayer`](calayer.md) — An object that manages image-based content and allows you to perform animations on that content.

### Conforms To

- [`CAMediaTiming`](camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`EAGLDrawable`](../opengles/eagldrawable.md) — iOS objects that implement the `EAGLDrawable` protocol can be used as a rendering surface and displayed to the screen by an `EAGLContext` object. In iOS 2.0, this protocol is implemented only by the `CAEAGLLayer` class, but in the future... *(deprecated)*
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Metal and OpenGL

- [`CAMetalLayer`](cametallayer.md) — A Core Animation layer that Metal can render into, typically displayed onscreen.
- [`CAMetalDrawable`](cametaldrawable.md) — A Metal drawable associated with a Core Animation layer.
- [`CAEDRMetadata`](caedrmetadata.md) — Metadata describing how extended dynamic range (EDR) values should be tone mapped.
- [`CAOpenGLLayer`](caopengllayer.md) — A layer that provides a layer suitable for rendering OpenGL content. *(deprecated)*
- [`CARenderer`](carenderer.md) — A layer that allows an application to render a layer tree into a Core OpenGL context.
