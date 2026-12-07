---
title: "CATiledLayer"
path: /documentation/quartzcore/catiledlayer
url: https://developer.apple.com/documentation/quartzcore/catiledlayer
kind: class
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATiledLayer

*Class*

A layer that provides a way to asynchronously provide tiles of the layer’s content, potentially cached at multiple levels of detail.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class CATiledLayer
```

## Overview

As more data is required by the renderer, the layer’s [`draw(in:)`](calayer/draw(in_)~4cf482.md) method is called on one or more background threads to supply the drawing operations to fill in one tile of data. The clip bounds and current transformation matrix (CTM) of the drawing context can be used to determine the bounds and resolution of the tile being requested.

Regions of the layer may be invalidated using the [`setNeedsDisplay(_:)`](calayer/setneedsdisplay(__)~e38427.md) method however the update will be asynchronous. While the next display update will most likely not contain the updated content, a future update will.

> **Important**
>
>  Do not attempt to directly modify the [`contents`](calayer/contents.md) property of a [`CATiledLayer`](catiledlayer.md) object. Doing so disables the ability of a tiled layer to asynchronously provide tiled content, effectively turning the layer into a regular [`CALayer`](calayer.md) object.

## Topics

### Visual Fade

- [`fadeDuration()`](catiledlayer/fadeduration().md) — The time, in seconds, that newly added images take to “fade-in” to the rendered representation of the tiled layer.

### Levels of detail

- [`levelsOfDetail`](catiledlayer/levelsofdetail.md) — The number of levels of detail maintained by this layer.
- [`levelsOfDetailBias`](catiledlayer/levelsofdetailbias.md) — The number of magnified levels of detail for this layer.

### Layer tile size

- [`tileSize`](catiledlayer/tilesize.md) — The maximum size of each tile used to create the layer’s content.

## Relationships

### Inherits From

- [`CALayer`](calayer.md) — An object that manages image-based content and allows you to perform animations on that content.

### Conforms To

- [`CAMediaTiming`](camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Advanced Layer Options

- [`CAScrollLayer`](cascrolllayer.md) — A layer that displays scrollable content larger than its own bounds.
- [`CATransformLayer`](catransformlayer.md) — Objects used to create true 3D layer hierarchies, rather than the flattened hierarchy rendering model used by other layer types.
- [`CAReplicatorLayer`](careplicatorlayer.md) — A layer that creates a specified number of sublayer copies with varying geometric, temporal, and color transformations.
