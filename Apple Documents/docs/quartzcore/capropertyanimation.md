---
title: "CAPropertyAnimation"
path: /documentation/quartzcore/capropertyanimation
url: https://developer.apple.com/documentation/quartzcore/capropertyanimation
kind: class
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CAPropertyAnimation

*Class*

An abstract subclass for creating animations that manipulate the value of layer properties.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class CAPropertyAnimation
```

## Overview

The property to animate is specified using a key path that is relative to the layer using the animation.

You do not create instances of [`CAPropertyAnimation`](capropertyanimation.md): to animate the properties of a Core Animation layer, create instance of the concrete subclasses [`CABasicAnimation`](cabasicanimation.md) or [`CAKeyframeAnimation`](cakeyframeanimation.md).

## Topics

### Animated Key Path

- [`keyPath`](capropertyanimation/keypath.md) — Specifies the key path the receiver animates.

### Property Value Calculation Behavior

- [`isCumulative`](capropertyanimation/iscumulative.md) — Determines if the value of the property is the value at the end of the previous repeat cycle, plus the value of the current repeat cycle.
- [`isAdditive`](capropertyanimation/isadditive.md) — Determines if the value specified by the animation is added to the current render tree value to produce the new render tree value.
- [`valueFunction`](capropertyanimation/valuefunction.md) — An optional value function that is applied to interpolated values.

### Creating an Animation

- [`init(keyPath:)`](capropertyanimation/init(keypath_)~4ee273.md) — Creates and returns an `CAPropertyAnimation` instance for the specified key path.

## Relationships

### Inherits From

- [`CAAnimation`](caanimation.md) — The abstract superclass for animations in Core Animation.

### Inherited By

- [`CABasicAnimation`](cabasicanimation.md) — An object that provides basic, single-keyframe animation capabilities for a layer property.
- [`CAKeyframeAnimation`](cakeyframeanimation.md) — An object that provides keyframe animation capabilities for a layer object.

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
- [`CABasicAnimation`](cabasicanimation.md) — An object that provides basic, single-keyframe animation capabilities for a layer property.
- [`CAKeyframeAnimation`](cakeyframeanimation.md) — An object that provides keyframe animation capabilities for a layer object.
- [`CASpringAnimation`](caspringanimation.md) — An animation that applies a spring-like force to a layer’s properties.
- [`CATransition`](catransition.md) — An object that provides an animated transition between a layer’s states.
- [`CAValueFunction`](cavaluefunction.md) — An object that provides a flexible method of defining animated transformations.
