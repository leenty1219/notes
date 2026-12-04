---
title: "CAEmitterLayer"
path: /documentation/quartzcore/caemitterlayer
url: https://developer.apple.com/documentation/quartzcore/caemitterlayer
kind: class
module: Core Animation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# CAEmitterLayer

*Class*

A layer that emits, animates, and renders a particle system.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
class CAEmitterLayer
```

## Overview

The particles, defined by instances of [`CAEmitterCell`](caemittercell.md), are drawn above the layer’s background color and border.

The following code shows how to set up a simple point (the default [`emitterShape`](caemitterlayer/emittershape.md) is [`point`](caemitterlayeremittershape/point.md)) particle emitter. It uses an image named `RadialGradient.png` as the cell contents and, by setting the emitter cell’s [`emissionRange`](caemittercell/emissionrange.md) to `2` × [`pi`](../swift/floatingpoint/pi.md), the particles are emitted in all directions.

```swift
let emitterLayer = CAEmitterLayer()
    
emitterLayer.emitterPosition = CGPoint(x: 320, y: 320)
    
let cell = CAEmitterCell()
cell.birthRate = 100
cell.lifetime = 10
cell.velocity = 100
cell.scale = 0.1
    
cell.emissionRange = CGFloat.pi * 2.0
cell.contents = UIImage(named: "RadialGradient.png")!.cgImage
    
emitterLayer.emitterCells = [cell]
    
view.layer.addSublayer(emitterLayer)
```

## Topics

### Specifying Particle Emitter Cells

- [`emitterCells`](caemitterlayer/emittercells.md) — The array emitter cells attached to the layer.

### Emitter Geometry

- [`renderMode`](caemitterlayer/rendermode.md) — Defines how particle cells are rendered into the layer.
- [`emitterPosition`](caemitterlayer/emitterposition.md) — The position of the center of the particle emitter. Animatable.
- [`emitterShape`](caemitterlayer/emittershape.md) — Specifies the emitter shape.
- [`emitterZPosition`](caemitterlayer/emitterzposition.md) — Specifies the center of the particle emitter shape along the z-axis. Animatable.
- [`emitterDepth`](caemitterlayer/emitterdepth.md) — Determines the depth of the emitter shape.
- [`emitterSize`](caemitterlayer/emittersize.md) — Determines the size of the particle emitter shape. Animatable.

### Emitter Cell Attribute Multipliers

- [`scale`](caemitterlayer/scale.md) — Defines a multiplier applied to the cell-defined particle scale.
- [`seed`](caemitterlayer/seed.md) — Specifies the seed used to initialize the random number generator.
- [`spin`](caemitterlayer/spin.md) — Defines a multiplier applied to the cell-defined particle spin. Animatable.
- [`velocity`](caemitterlayer/velocity.md) — Defines a multiplier applied to the cell-defined particle velocity. Animatable.
- [`birthRate`](caemitterlayer/birthrate.md) — Defines a multiplier that is applied to the cell-defined birth rate. Animatable
- [`emitterMode`](caemitterlayer/emittermode.md) — Specifies the emitter mode.
- [`lifetime`](caemitterlayer/lifetime.md) — Defines a multiplier applied to the cell-defined lifetime range when particles are created. Animatable.
- [`preservesDepth`](caemitterlayer/preservesdepth.md) — Defines whether the layer flattens the particles into its plane.

### Constants

- [Emitter Shape](emitter-shape.md) — The emission shape is a one, two or three dimensional shape that defines where the emitted particles originate. The shapes are defined by a subset of [`emitterPosition`](caemitterlayer/emitterposition.md), [`emitterZPosition`](caemitterl...
- [Emitter Modes](emitter-modes.md) — These constants specify the possible emitter modes. They are used by the [`emitterMode`](caemitterlayer/emittermode.md) property.
- [Emitter Render Order](emitter-render-order.md) — These constants specify the order that emitter cells are composited. They are used by the [`renderMode`](caemitterlayer/rendermode.md) property.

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

### Particle Systems

- [`CAEmitterCell`](caemittercell.md) — The definition of a particle emitted by a particle layer.
