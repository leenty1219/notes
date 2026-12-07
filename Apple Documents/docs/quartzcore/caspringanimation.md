---
title: "CASpringAnimation"
path: /documentation/quartzcore/caspringanimation
url: https://developer.apple.com/documentation/quartzcore/caspringanimation
kind: class
module: Core Animation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# CASpringAnimation

*Class*

An animation that applies a spring-like force to a layer’s properties.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
class CASpringAnimation
```

## Overview

You would typically use a spring animation to animate a layer’s position so that it appears to be pulled towards a target by a spring. The further the layer is from the target, the greater the acceleration towards it is.

[`CASpringAnimation`](caspringanimation.md) allows control over physically based attributes such as the spring’s damping and stiffness.

You can use a spring animation to animation properties of a layer other than its position. The following code shows how to create a spring animation that bounces a layer into view by animating its scale from `0` to `1`. Because the spring animation can overshoot its [`toValue`](cabasicanimation/tovalue.md), the animated layer may exceed its frame.

```swift
let springAnimation = CASpringAnimation(keyPath: "transform.scale")

springAnimation.fromValue = 0
springAnimation.toValue = 1
```

## Topics

### Configuring Physical Attributes

- [`damping`](caspringanimation/damping.md) — Defines how the spring’s motion should be damped due to the forces of friction.
- [`initialVelocity`](caspringanimation/initialvelocity.md) — The initial velocity of the object attached to the spring.
- [`mass`](caspringanimation/mass.md) — The mass of the object attached to the end of the spring.
- [`settlingDuration`](caspringanimation/settlingduration.md) — The estimated duration required for the spring system to be considered at rest.
- [`stiffness`](caspringanimation/stiffness.md) — The spring stiffness coefficient.

### Initializers

- [`init(perceptualDuration:bounce:)`](caspringanimation/init(perceptualduration_bounce_)~44dd5e.md)

### Instance Properties

- [`allowsOverdamping`](caspringanimation/allowsoverdamping.md)
- [`bounce`](caspringanimation/bounce.md)
- [`perceptualDuration`](caspringanimation/perceptualduration.md)

## Relationships

### Inherits From

- [`CABasicAnimation`](cabasicanimation.md) — An object that provides basic, single-keyframe animation capabilities for a layer property.

### Conforms To

- [`CAAction`](caaction.md) — An interface that allows instances to respond to actions triggered by a Core Animation layer change.
- [`CAMediaTiming`](camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Animation

- [`CAAnimation`](caanimation.md) — The abstract superclass for animations in Core Animation.
- [`CAAnimationDelegate`](caanimationdelegate.md) — Methods your app can implement to respond when animations start and stop.
- [`CAPropertyAnimation`](capropertyanimation.md) — An abstract subclass for creating animations that manipulate the value of layer properties.
- [`CABasicAnimation`](cabasicanimation.md) — An object that provides basic, single-keyframe animation capabilities for a layer property.
- [`CAKeyframeAnimation`](cakeyframeanimation.md) — An object that provides keyframe animation capabilities for a layer object.
- [`CATransition`](catransition.md) — An object that provides an animated transition between a layer’s states.
- [`CAValueFunction`](cavaluefunction.md) — An object that provides a flexible method of defining animated transformations.
