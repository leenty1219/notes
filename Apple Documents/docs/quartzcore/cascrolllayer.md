---
title: "CAScrollLayer"
path: /documentation/quartzcore/cascrolllayer
url: https://developer.apple.com/documentation/quartzcore/cascrolllayer
kind: class
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CAScrollLayer

*Class*

A layer that displays scrollable content larger than its own bounds.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class CAScrollLayer
```

## Overview

The [`CAScrollLayer`](cascrolllayer.md) class is a subclass of [`CALayer`](calayer.md) that simplifies displaying a portion of a layer. The extent of the scrollable area of the [`CAScrollLayer`](cascrolllayer.md) is defined by the layout of its sublayers. The visible portion of the layer content is set by specifying the origin as a point or a rectangular area of the contents to be displayed. [`CAScrollLayer`](cascrolllayer.md) does not provide keyboard or mouse event-handling, nor does it provide visible scrollers.

## Topics

### Scrolling constraints

- [`scrollMode`](cascrolllayer/scrollmode.md) — Defines the axes in which the layer may be scrolled.

### Scrolling the layer

- [`scroll(to:)`](cascrolllayer/scroll(to_)-37q0p~1c5d34.md) — Changes the origin of the receiver to the specified point.
- [`scroll(to:)`](cascrolllayer/scroll(to_)-782vd~71b045.md) — Scroll the contents of the receiver to ensure that the rectangle is visible.

### Constants

- [Scroll Modes](scroll-modes.md) — These constants describe the supported scroll modes used by the [`scrollMode`](cascrolllayer/scrollmode.md) property.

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

- [`CATiledLayer`](catiledlayer.md) — A layer that provides a way to asynchronously provide tiles of the layer’s content, potentially cached at multiple levels of detail.
- [`CATransformLayer`](catransformlayer.md) — Objects used to create true 3D layer hierarchies, rather than the flattened hierarchy rendering model used by other layer types.
- [`CAReplicatorLayer`](careplicatorlayer.md) — A layer that creates a specified number of sublayer copies with varying geometric, temporal, and color transformations.
