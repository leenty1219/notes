---
title: "CAAction"
path: /documentation/quartzcore/caaction
url: https://developer.apple.com/documentation/quartzcore/caaction
kind: protocol
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CAAction

*Protocol*

An interface that allows instances to respond to actions triggered by a Core Animation layer change.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
protocol CAAction
```

## Overview

When queried with an action identifier (a key path, an external action name, or a predefined action identifier) a layer returns the appropriate action object–which must implement the [`CAAction`](caaction.md) protocol–and sends it a [`run(forKey:object:arguments:)`](caaction/run(forkey_object_arguments_)~10e989.md) message.

## Topics

### Responding to an action

- [`run(forKey:object:arguments:)`](caaction/run(forkey_object_arguments_)~10e989.md) — Called to trigger the action specified by the identifier.

## Relationships

### Conforming Types

- [`CAAnimation`](caanimation.md) — The abstract superclass for animations in Core Animation.
- [`CAAnimationGroup`](caanimationgroup.md) — An object that allows multiple animations to be grouped and run concurrently.
- [`CABasicAnimation`](cabasicanimation.md) — An object that provides basic, single-keyframe animation capabilities for a layer property.
- [`CAKeyframeAnimation`](cakeyframeanimation.md) — An object that provides keyframe animation capabilities for a layer object.
- [`CAPropertyAnimation`](capropertyanimation.md) — An abstract subclass for creating animations that manipulate the value of layer properties.
- [`CASpringAnimation`](caspringanimation.md) — An animation that applies a spring-like force to a layer’s properties.
- [`CATransition`](catransition.md) — An object that provides an animated transition between a layer’s states.

## See Also

### Layer Basics

- [`CALayer`](calayer.md) — An object that manages image-based content and allows you to perform animations on that content.
- [`CALayerDelegate`](calayerdelegate.md) — Methods your app can implement to respond to layer-related events.
- [`CAConstraint`](caconstraint.md) — A representation of a single layout constraint between two layers.
- [`CALayoutManager`](calayoutmanager.md) — Methods that allow an object to manage the layout of a layer and its sublayers.
- [`CAConstraintLayoutManager`](caconstraintlayoutmanager.md) — An object that provides a constraint-based layout manager.
