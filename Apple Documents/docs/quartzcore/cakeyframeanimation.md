---
title: "CAKeyframeAnimation"
path: /documentation/quartzcore/cakeyframeanimation
url: https://developer.apple.com/documentation/quartzcore/cakeyframeanimation
kind: class
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CAKeyframeAnimation

*Class*

An object that provides keyframe animation capabilities for a layer object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class CAKeyframeAnimation
```

## Overview

You create a [`CAKeyframeAnimation`](cakeyframeanimation.md) object using the inherited [`init(keyPath:)`](capropertyanimation/init(keypath_)~4ee273.md) method, specifying the key path of the property that you want to animate on the layer. You can then specify the keyframe values to use to control the timing and animation behavior.

For most types of animations, you specify the keyframe values using the [`values`](cakeyframeanimation/values.md) and [`keyTimes`](cakeyframeanimation/keytimes.md) properties. During the animation, Core Animation generates intermediate values by interpolating between the values you provide. When animating a value that is a coordinate point, such as the layer’s position, you can specify a [`path`](cakeyframeanimation/path.md) for that point to follow instead of individual values. The pacing of the animation is controlled by the timing information you provide.

The following code shows how to create a keyframe animation that animates a layer’s background color from red to green to blue over a two second duration.

```swift
let colorKeyframeAnimation = CAKeyframeAnimation(keyPath: "backgroundColor")

colorKeyframeAnimation.values = [UIColor.red.cgColor,
                                 UIColor.green.cgColor,
                                 UIColor.blue.cgColor]
colorKeyframeAnimation.keyTimes = [0, 0.5, 1]
colorKeyframeAnimation.duration = 2
```

## Topics

### Providing keyframe values

- [`values`](cakeyframeanimation/values.md) — An array of objects that specify the keyframe values to use for the animation.
- [`path`](cakeyframeanimation/path.md) — The path for a point-based property to follow.

### Keyframe timing

- [`keyTimes`](cakeyframeanimation/keytimes.md) — An optional array of `NSNumber` objects that define the time at which to apply a given keyframe segment.
- [`timingFunctions`](cakeyframeanimation/timingfunctions.md) — An optional array of `CAMediaTimingFunction` objects that define the pacing for each keyframe segment.
- [`calculationMode`](cakeyframeanimation/calculationmode.md) — Specifies how intermediate keyframe values are calculated by the receiver.

### Rotation Mode Attribute

- [`rotationMode`](cakeyframeanimation/rotationmode.md) — Determines whether objects animating along the path rotate to match the path tangent.

### Cubic Mode Attributes

- [`tensionValues`](cakeyframeanimation/tensionvalues.md) — An array of numbers that define the tightness of the curve.
- [`continuityValues`](cakeyframeanimation/continuityvalues.md) — An array of numbers that define the sharpness of the timing curve’s corners.
- [`biasValues`](cakeyframeanimation/biasvalues.md) — An array of numbers that define the position of the curve relative to a control point.

### Constants

- [Rotation Mode Values](rotation-mode-values.md) — These constants are used by the [`rotationMode`](cakeyframeanimation/rotationmode.md) property.
- [Value calculation modes](value-calculation-modes.md) — These constants are used by the [`calculationMode`](cakeyframeanimation/calculationmode.md) property.

## Relationships

### Inherits From

- [`CAPropertyAnimation`](capropertyanimation.md) — An abstract subclass for creating animations that manipulate the value of layer properties.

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
- [`CASpringAnimation`](caspringanimation.md) — An animation that applies a spring-like force to a layer’s properties.
- [`CATransition`](catransition.md) — An object that provides an animated transition between a layer’s states.
- [`CAValueFunction`](cavaluefunction.md) — An object that provides a flexible method of defining animated transformations.
