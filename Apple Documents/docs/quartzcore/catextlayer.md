---
title: "CATextLayer"
path: /documentation/quartzcore/catextlayer
url: https://developer.apple.com/documentation/quartzcore/catextlayer
kind: class
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATextLayer

*Class*

A layer that provides simple text layout and rendering of plain or attributed strings.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class CATextLayer
```

## Overview

The first line is aligned to the top of the layer.

> **Note**
>
>  `CATextLayer` disables sub-pixel antialiasing when rendering text. Text can only be drawn using sub-pixel antialiasing when it is composited into an existing opaque background at the same time that it’s rasterized. There is no way to draw text with sub-pixel antialiasing by itself, whether into an image or a layer, in advance of having the background pixels to weave the text pixels into. Setting the `opacity` property of the layer to [`true`](../swift/true.md) does not change the rendering mode.

> **Note**
>
>  In macOS, when a `CATextLayer` instance is positioned using the [`CAConstraintLayoutManager`](caconstraintlayoutmanager.md) class the bounds of the layer is resized to fit the text content.

## Topics

### Getting and Setting the Text

- [`string`](catextlayer/string.md) — The text to be rendered by the receiver.

### Text Visual Properties

- [`font`](catextlayer/font.md) — The font used to render the receiver’s text.
- [`fontSize`](catextlayer/fontsize.md) — The font size used to render the receiver’s text. Animatable.
- [`foregroundColor`](catextlayer/foregroundcolor.md) — The color used to render the receiver’s text. Animatable.
- [`allowsFontSubpixelQuantization`](catextlayer/allowsfontsubpixelquantization.md) — Determines whether to allow subpixel quantization for the graphics context used for text rendering.

### Text Alignment and Truncation

- [`isWrapped`](catextlayer/iswrapped.md) — Determines whether the text is wrapped to fit within the receiver’s bounds.
- [`alignmentMode`](catextlayer/alignmentmode.md) — Determines how individual lines of text are horizontally aligned within the receiver’s bounds.
- [`truncationMode`](catextlayer/truncationmode.md) — Determines how the text is truncated to fit within the receiver’s bounds.

### Constants

- [Truncation modes](truncation-modes.md) — These constants are used by the [`truncationMode`](catextlayer/truncationmode.md) property.
- [Horizontal alignment modes](horizontal-alignment-modes.md) — These constants are used by the [`alignmentMode`](catextlayer/alignmentmode.md) property.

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

### Text, Shapes, and Gradients

- [`CAShapeLayer`](cashapelayer.md) — A layer that draws a cubic Bezier spline in its coordinate space.
- [`CAGradientLayer`](cagradientlayer.md) — A layer that draws a color gradient over its background color, filling the shape of the layer.
