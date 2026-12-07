---
title: "CABasicAnimation"
path: /documentation/quartzcore/cabasicanimation
url: https://developer.apple.com/documentation/quartzcore/cabasicanimation
kind: class
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CABasicAnimation

*Class*

An object that provides basic, single-keyframe animation capabilities for a layer property.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class CABasicAnimation
```

## Overview

You create an instance of  [`CABasicAnimation`](cabasicanimation.md) using the inherited [`init(keyPath:)`](capropertyanimation/init(keypath_)~4ee273.md) method, specifying the key path of the property to be animated in the render tree.

For example, you can animate a layer’s scalar (i.e. containing a single value) properties such as its [`opacity`](calayer/opacity.md). The following code fades in a layer by animating its opacity from `0` to `1`.

```swift
let animation = CABasicAnimation(keyPath: "opacity") 
animation.fromValue = 0 
animation.toValue = 1
```

Non-scalar properties, such as [`backgroundColor`](calayer/backgroundcolor.md), can also be animated. Core Animation will interpolate between the [`fromValue`](cabasicanimation/fromvalue.md) color and the [`toValue`](cabasicanimation/tovalue.md) color. The animation created in the following code fades a layer’s background color from red to blue.

```swift
let animation = CABasicAnimation(keyPath: "backgroundColor")
animation.fromValue = NSColor.red.cgColor
animation.toValue = NSColor.blue.cgColor
```

If you want to animate the individual components of a non-scalar property with different values, you pass the values to [`toValue`](cabasicanimation/tovalue.md) and [`fromValue`](cabasicanimation/fromvalue.md) as arrays. The following animation moves a layer from `(0, 0)` to `(100, 100)`.

```swift
let animation = CABasicAnimation(keyPath: "position")
animation.fromValue = [0, 0]
animation.toValue = [100, 100]
```

The `keyPath` can access the individual components of a property. For example, the following animation stretches a layer by animating its [`transform`](calayer/transform.md) object’s `x` from `1` to `2`.

```swift
let animation = CABasicAnimation(keyPath: "transform.scale.x")
animation.fromValue = 1
animation.toValue = 2
```

### Setting Interpolation Values

The [`fromValue`](cabasicanimation/fromvalue.md), [`byValue`](cabasicanimation/byvalue.md) and [`toValue`](cabasicanimation/tovalue.md) properties define the values being interpolated between. All are optional, and no more than two should be non-`nil`. The object type should match the type of the property being animated.

The interpolation values are used as follows:

- Both [`fromValue`](cabasicanimation/fromvalue.md) and [`toValue`](cabasicanimation/tovalue.md) are non-`nil`. Interpolates between [`fromValue`](cabasicanimation/fromvalue.md) and [`toValue`](cabasicanimation/tovalue.md).
- [`fromValue`](cabasicanimation/fromvalue.md) and [`byValue`](cabasicanimation/byvalue.md) are non-`nil`. Interpolates between [`fromValue`](cabasicanimation/fromvalue.md) and ([`fromValue`](cabasicanimation/fromvalue.md) + [`byValue`](cabasicanimation/byvalue.md)).
- [`byValue`](cabasicanimation/byvalue.md) and [`toValue`](cabasicanimation/tovalue.md) are non-`nil`. Interpolates between ([`toValue`](cabasicanimation/tovalue.md) - [`byValue`](cabasicanimation/byvalue.md)) and [`toValue`](cabasicanimation/tovalue.md).
- [`fromValue`](cabasicanimation/fromvalue.md) is non-`nil`. Interpolates between [`fromValue`](cabasicanimation/fromvalue.md) and the current presentation value of the property.
- [`toValue`](cabasicanimation/tovalue.md) is non-`nil`. Interpolates between the current value of `keyPath` in the target layer’s presentation layer and [`toValue`](cabasicanimation/tovalue.md).
- [`byValue`](cabasicanimation/byvalue.md) is non-`nil`. Interpolates between the current value of `keyPath` in the target layer’s presentation layer and that value plus [`byValue`](cabasicanimation/byvalue.md).
- All properties are `nil`. Interpolates between the previous value of `keyPath` in the target layer’s presentation layer and the current value of  `keyPath` in the target layer’s presentation layer.

## Topics

### Interpolation values

- [`fromValue`](cabasicanimation/fromvalue.md) — Defines the value the receiver uses to start interpolation.
- [`toValue`](cabasicanimation/tovalue.md) — Defines the value the receiver uses to end interpolation.
- [`byValue`](cabasicanimation/byvalue.md) — Defines the value the receiver uses to perform relative interpolation.

## Relationships

### Inherits From

- [`CAPropertyAnimation`](capropertyanimation.md) — An abstract subclass for creating animations that manipulate the value of layer properties.

### Inherited By

- [`CASpringAnimation`](caspringanimation.md) — An animation that applies a spring-like force to a layer’s properties.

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
- [`CAKeyframeAnimation`](cakeyframeanimation.md) — An object that provides keyframe animation capabilities for a layer object.
- [`CASpringAnimation`](caspringanimation.md) — An animation that applies a spring-like force to a layer’s properties.
- [`CATransition`](catransition.md) — An object that provides an animated transition between a layer’s states.
- [`CAValueFunction`](cavaluefunction.md) — An object that provides a flexible method of defining animated transformations.
