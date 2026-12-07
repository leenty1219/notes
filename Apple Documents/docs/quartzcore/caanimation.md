---
title: "CAAnimation"
path: /documentation/quartzcore/caanimation
url: https://developer.apple.com/documentation/quartzcore/caanimation
kind: class
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CAAnimation

*Class*

The abstract superclass for animations in Core Animation.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class CAAnimation
```

## Mentioned in

- [Optimizing iPhone and iPad apps to support ProMotion displays](optimizing-iphone-and-ipad-apps-to-support-promotion-displays.md)

## Overview

`CAAnimation` provides the basic support for the [`CAMediaTiming`](camediatiming.md) and [`CAAction`](caaction.md) protocols. You do not create instance of [`CAAnimation`](caanimation.md): to animate Core Animation layers or SceneKit objects, create instances of the concrete subclasses [`CABasicAnimation`](cabasicanimation.md), [`CAKeyframeAnimation`](cakeyframeanimation.md), [`CAAnimationGroup`](caanimationgroup.md), or [`CATransition`](catransition.md).

### Animating Core Animation Layers

You can animate the contents of your iOS or macOS app’s user interface by attaching animations to [`CALayer`](calayer.md) objects. For more information, see [Core Animation Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreAnimation_guide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004514).

### Animating Scene Kit Content

In Scene Kit, animation objects represent not only property-based animations, but also animations of geometry data created with external 3D authoring tools and loaded from a scene file. You use the properties of the [`CAAnimation`](caanimation.md) object representing a geometry animation to control its timing, monitor its progress, and attach actions for Scene Kit to trigger during the animation. You can attach animations to Scene Kit objects that adopt the [`SCNAnimatable`](../scenekit/scnanimatable.md) protocol, including nodes, geometries, and materials.

In a Scene Kit app, [`CAAnimation`](caanimation.md) objects support additional methods and properties, listed under Controlling SceneKit Animation Timing, Fading between SceneKit Animations, and Attaching SceneKit Animation Events.

## Topics

### Creating an Animation

- [`init(SCNAnimation:)`](caanimation/init(scnanimation_)~63f081.md) — Creates an animation from a SceneKit animation.

### Animation Attributes

- [`isRemovedOnCompletion`](caanimation/isremovedoncompletion.md) — Determines if the animation is removed from the target layer’s animations upon completion.
- [`timingFunction`](caanimation/timingfunction.md) — An optional timing function defining the pacing of the animation.

### Providing Default Values

- [`defaultValue(forKey:)`](caanimation/defaultvalue(forkey_)~55bd2c.md) — Specifies the default value of the property with the specified key.

### Designating a Delegate

- [`delegate`](caanimation/delegate.md) — Specifies the receiver’s delegate object.

### Archiving Properties

- [`shouldArchiveValue(forKey:)`](caanimation/shouldarchivevalue(forkey_)~13fc35.md) — Specifies whether the value of the property for a given key is archived.

### Controlling SceneKit Animation Timing

- [`usesSceneTimeBase`](caanimation/usesscenetimebase.md) — For animations attached to SceneKit objects, a Boolean value that determines whether the animation is evaluated using the scene time or the system time.

### Fading between SceneKit Animations

- [`fadeInDuration`](caanimation/fadeinduration.md) — For animations attached to SceneKit objects, the duration for transitioning into the animation’s effect as it begins.
- [`fadeOutDuration`](caanimation/fadeoutduration.md) — For animations attached to SceneKit objects, the duration for transitioning out of the animation’s effect as it ends.

### Attaching SceneKit Animation Events

- [`animationEvents`](caanimation/animationevents.md) — For animations attached to SceneKit objects, a list of events attached to an animation.

### Initializers

- [`init(SCNAnimation:)`](caanimation/init(scnanimation_)~63f081.md) — Creates an animation from a SceneKit animation.
- [`init(coder:)`](caanimation/init(coder_)~4dd5ba.md)

### Instance Properties

- [`preferredFrameRateRange`](caanimation/preferredframeraterange.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CAAnimationGroup`](caanimationgroup.md) — An object that allows multiple animations to be grouped and run concurrently.
- [`CAPropertyAnimation`](capropertyanimation.md) — An abstract subclass for creating animations that manipulate the value of layer properties.
- [`CATransition`](catransition.md) — An object that provides an animated transition between a layer’s states.

### Conforms To

- [`CAAction`](caaction.md) — An interface that allows instances to respond to actions triggered by a Core Animation layer change.
- [`CAMediaTiming`](camediatiming.md) — Methods that model a hierarchical timing system, allowing objects to map time between their parent and local time.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`SCNAnimationProtocol`](../scenekit/scnanimationprotocol.md) *(deprecated)*

## See Also

### Animation

- [`CAAnimationDelegate`](caanimationdelegate.md) — Methods your app can implement to respond when animations start and stop.
- [`CAPropertyAnimation`](capropertyanimation.md) — An abstract subclass for creating animations that manipulate the value of layer properties.
- [`CABasicAnimation`](cabasicanimation.md) — An object that provides basic, single-keyframe animation capabilities for a layer property.
- [`CAKeyframeAnimation`](cakeyframeanimation.md) — An object that provides keyframe animation capabilities for a layer object.
- [`CASpringAnimation`](caspringanimation.md) — An animation that applies a spring-like force to a layer’s properties.
- [`CATransition`](catransition.md) — An object that provides an animated transition between a layer’s states.
- [`CAValueFunction`](cavaluefunction.md) — An object that provides a flexible method of defining animated transformations.
