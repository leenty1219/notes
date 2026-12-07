---
title: "CAMediaTiming"
path: /documentation/quartzcore/camediatiming
url: https://developer.apple.com/documentation/quartzcore/camediatiming
kind: protocol
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CAMediaTiming

*Protocol*

Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
protocol CAMediaTiming
```

## Overview

Absolute time is defined as mach time converted to seconds. The [`CACurrentMediaTime()`](cacurrentmediatime().md) function is provided as a convenience for getting the current absolute time.

The conversion from parent time to local time has two stages:

1. Conversion to “active local time.” This includes the point at which the object appears in the parent object’s timeline and how fast it plays relative to the parent.
2. Conversion from “active local time” to “basic local time.” The timing model allows for objects to repeat their basic duration multiple times and, optionally, to play backwards before repeating.

## Topics

### Animation Start Time

- [`beginTime`](camediatiming/begintime.md) — Specifies the begin time of the receiver in relation to its parent object, if applicable.
- [`timeOffset`](camediatiming/timeoffset.md) — Specifies an additional time offset in active local time.

### Repeating Animations

- [`repeatCount`](camediatiming/repeatcount.md) — Determines the number of times the animation will repeat.
- [`repeatDuration`](camediatiming/repeatduration.md) — Determines how many seconds the animation will repeat for.

### Duration and Speed

- [`duration`](camediatiming/duration.md) — Specifies the basic duration of the animation, in seconds.
- [`speed`](camediatiming/speed.md) — Specifies how time is mapped to receiver’s time space from the parent time space.

### Playback Modes

- [`autoreverses`](camediatiming/autoreverses.md) — Determines if the receiver plays in the reverse upon completion.
- [`fillMode`](camediatiming/fillmode.md) — Determines if the receiver’s presentation is frozen or removed once its active duration has completed.

### Constants

- [Fill Modes](fill-modes.md) — These constants determine how the timed object behaves once its active duration has completed. They are used with the [`fillMode`](camediatiming/fillmode.md) property.

## Relationships

### Conforming Types

- [`CAAnimation`](caanimation.md) — The abstract superclass for animations in Core Animation.
- [`CAAnimationGroup`](caanimationgroup.md) — An object that allows multiple animations to be grouped and run concurrently.
- [`CABasicAnimation`](cabasicanimation.md) — An object that provides basic, single-keyframe animation capabilities for a layer property.
- [`CAEAGLLayer`](caeagllayer.md) — A layer that supports drawing OpenGL content in iOS and tvOS applications. *(deprecated)*
- [`CAEmitterCell`](caemittercell.md) — The definition of a particle emitted by a particle layer.
- [`CAEmitterLayer`](caemitterlayer.md) — A layer that emits, animates, and renders a particle system.
- [`CAGradientLayer`](cagradientlayer.md) — A layer that draws a color gradient over its background color, filling the shape of the layer.
- [`CAKeyframeAnimation`](cakeyframeanimation.md) — An object that provides keyframe animation capabilities for a layer object.
- [`CALayer`](calayer.md) — An object that manages image-based content and allows you to perform animations on that content.
- [`CAMetalLayer`](cametallayer.md) — A Core Animation layer that Metal can render into, typically displayed onscreen.
- [`CAOpenGLLayer`](caopengllayer.md) — A layer that provides a layer suitable for rendering OpenGL content. *(deprecated)*
- [`CAPropertyAnimation`](capropertyanimation.md) — An abstract subclass for creating animations that manipulate the value of layer properties.
- [`CAReplicatorLayer`](careplicatorlayer.md) — A layer that creates a specified number of sublayer copies with varying geometric, temporal, and color transformations.
- [`CAScrollLayer`](cascrolllayer.md) — A layer that displays scrollable content larger than its own bounds.
- [`CAShapeLayer`](cashapelayer.md) — A layer that draws a cubic Bezier spline in its coordinate space.
- [`CASpringAnimation`](caspringanimation.md) — An animation that applies a spring-like force to a layer’s properties.
- [`CATextLayer`](catextlayer.md) — A layer that provides simple text layout and rendering of plain or attributed strings.
- [`CATiledLayer`](catiledlayer.md) — A layer that provides a way to asynchronously provide tiles of the layer’s content, potentially cached at multiple levels of detail.
- [`CATransformLayer`](catransformlayer.md) — Objects used to create true 3D layer hierarchies, rather than the flattened hierarchy rendering model used by other layer types.
- [`CATransition`](catransition.md) — An object that provides an animated transition between a layer’s states.

## See Also

### Animation Timing

- [`CACurrentMediaTime()`](cacurrentmediatime().md) — Returns the current absolute time, in seconds.
- [`CAMediaTimingFunction`](camediatimingfunction.md) — A function that defines the pacing of an animation as a timing curve.
- [`CADisplayLink`](cadisplaylink.md) — A timer object that allows your app to synchronize its drawing to the refresh rate of the display.
- [`CAMetalDisplayLink`](cametaldisplaylink.md) — A class your Metal app uses to register for callbacks to synchronize its animations for a display.
- [`CAMetalDisplayLink.Update`](cametaldisplaylink/update.md) — Stores information about a single update from a Metal display link instance.
- [`CAMetalDisplayLinkDelegate`](cametaldisplaylinkdelegate.md) — A protocol your app implements to respond to callbacks from Core Animation for a Metal display link.
