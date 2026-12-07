---
title: "CATransition"
path: /documentation/quartzcore/catransition
url: https://developer.apple.com/documentation/quartzcore/catransition
kind: class
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATransition

*Class*

An object that provides an animated transition between a layer’s states.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
class CATransition
```

## Overview

You can transition between a layer’s states by creating and adding a [`CATransition`](catransition.md) object to it. The default transition is a cross fade, but you can specify different effects from a set of predefined transitions.

The following code shows how you can transition between the two states of a [`CATextLayer`](catextlayer.md) named `transitioningLayer`. When the layer is first created, its [`backgroundColor`](calayer/backgroundcolor.md) is set to red and its [`string`](catextlayer/string.md) property is set to `Red`. When the `runTransition()` function is called, a new [`CATransition`](catransition.md) object is created and added to `transitioningLayer`, and the state of the layer is changed so that its background color is blue and its rendered text reads `Blue`.

The end result is that the push transition animates the red state from left to right with the blue state entering the scene from the left.

```swift
let transitioningLayer = CATextLayer()
     
override func viewDidLoad() {
    super.viewDidLoad()
    transitioningLayer.frame = CGRect(x: 10, y: 10,
                                      width: 320, height: 160)
    
    view.layer.addSublayer(transitioningLayer)
    
    // Initial "red" state
    transitioningLayer.backgroundColor = UIColor.red.cgColor
    transitioningLayer.string = "Red"
}
      
   
func runTransition() {
    let transition = CATransition()
    transition.duration = 2
    
    transition.type = kCATransitionPush
    
    transitioningLayer.add(transition,
                           forKey: "transition")
    
    // Transition to "blue" state
    transitioningLayer.backgroundColor = UIColor.blue.cgColor
    transitioningLayer.string = "Blue"
}
```

## Topics

### Transition start and end point

- [`startProgress`](catransition/startprogress.md) — Indicates the start point of the receiver as a fraction of the entire transition.
- [`endProgress`](catransition/endprogress.md) — Indicates the end point of the receiver as a fraction of the entire transition.

### Transition Properties

- [`type`](catransition/type.md) — Specifies the predefined transition type.
- [`subtype`](catransition/subtype.md) — Specifies an optional subtype that indicates the direction for the predefined motion-based transitions.

### Custom transition filter

- [`filter`](catransition/filter.md) — An optional Core Image filter object that provides the transition.

### Constants

- [Common Transition Types](common-transition-types.md) — These constants specify the transition types that can be used with the [`type`](catransition/type.md) property.
- [Common Transition Subtypes](common-transition-subtypes.md) — These constants specify the direction of motion-based transitions. They are used with the [`subtype`](catransition/subtype.md) property.

## Relationships

### Inherits From

- [`CAAnimation`](caanimation.md) — The abstract superclass for animations in Core Animation.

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
- [`CASpringAnimation`](caspringanimation.md) — An animation that applies a spring-like force to a layer’s properties.
- [`CAValueFunction`](cavaluefunction.md) — An object that provides a flexible method of defining animated transformations.
