---
title: "CAConstraint"
path: /documentation/quartzcore/caconstraint
url: https://developer.apple.com/documentation/quartzcore/caconstraint
kind: class
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS 10.5+"
---

# CAConstraint

*Class*

A representation of a single layout constraint between two layers.

**Availability:** Mac Catalyst 13.1+, macOS 10.5+

```swift
class CAConstraint
```

## Overview

Each [`CAConstraint`](caconstraint.md) instance encapsulates one geometry relationship between two layers on the same axis.

Sibling layers are referenced by name, using the name property of each layer. The special name `superlayer` is used to refer to the layer’s superlayer.

For example, to specify that a layer should be horizontally centered in its superview you would use the following:

**Swift**

```swift
let theConstraint = CAConstraint(attribute: .midX,
                                 relativeTo: "superlayer",
                                 attribute: .midX)
```

**Objective-C**

```objc
theConstraint=[CAConstraint constraintWithAttribute:kCAConstraintMidX
                                         relativeTo:@"superlayer"
                                         attribute:kCAConstraintMidX];
```

A minimum of two relationships must be specified per axis. If you specify constraints for the left and right edges of a layer, the width will vary. If you specify constraints for the left edge and the width, the right edge of the layer will move relative to the superlayer’s frame. Often you’ll specify only a single edge constraint, the layer’s size in the same axis will be used as the second relationship.

> **Important**
>
>  It is possible to create constraints that result in circular references to the same attributes. In cases where the layout is unable to be computed the behavior is undefined.

## Topics

### Create a New Constraint

- [`init(attribute:relativeTo:attribute:offset:)`](caconstraint/init(attribute_relativeto_attribute_offset_)~30b75d.md) — Creates and returns an `CAConstraint` object with the specified parameters.
- [`init(attribute:relativeTo:attribute:)`](caconstraint/init(attribute_relativeto_attribute_)~2f0e45.md) — Creates and returns an `CAConstraint` object with the specified parameters.
- [`init(attribute:relativeTo:attribute:scale:offset:)`](caconstraint/init(attribute_relativeto_attribute_scale_offset_)~14b6df.md) — Returns an `CAConstraint` object with the specified parameters. Designated initializer.

### Accessing Constraint Values

- [`attribute`](caconstraint/attribute.md) — The attribute the constraint affects.
- [`offset`](caconstraint/offset.md) — Offset value of the constraint attribute.
- [`scale`](caconstraint/scale.md) — Scale factor of the constraint attribute.
- [`sourceAttribute`](caconstraint/sourceattribute.md) — The constraint attribute of the layer the receiver is calculated relative to
- [`sourceName`](caconstraint/sourcename.md) — Name of the layer that the constraint is calculated relative to.

### Constants

- [`CAConstraintAttribute`](caconstraintattribute.md) — The constraint attribute type.

### Initializers

- [`init(coder:)`](caconstraint/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Layer Basics

- [`CALayer`](calayer.md) — An object that manages image-based content and allows you to perform animations on that content.
- [`CALayerDelegate`](calayerdelegate.md) — Methods your app can implement to respond to layer-related events.
- [`CALayoutManager`](calayoutmanager.md) — Methods that allow an object to manage the layout of a layer and its sublayers.
- [`CAConstraintLayoutManager`](caconstraintlayoutmanager.md) — An object that provides a constraint-based layout manager.
- [`CAAction`](caaction.md) — An interface that allows instances to respond to actions triggered by a Core Animation layer change.
