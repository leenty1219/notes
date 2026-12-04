---
title: "constraintWithAttribute:relativeTo:attribute:scale:offset:"
path: /documentation/quartzcore/caconstraint/constraintwithattribute:relativeto:attribute:scale:offset:
url: https://developer.apple.com/documentation/quartzcore/caconstraint/constraintwithattribute:relativeto:attribute:scale:offset:
kind: method
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS 10.5+"
---

# constraintWithAttribute:relativeTo:attribute:scale:offset:

*Type Method*

Creates and returns an `CAConstraint` object with the specified parameters.

**Availability:** Mac Catalyst 13.1+, macOS 10.5+

```occ
+ (instancetype) constraintWithAttribute:(CAConstraintAttribute) attr relativeTo:(NSString *) srcId attribute:(CAConstraintAttribute) srcAttr scale:(CGFloat) m offset:(CGFloat) c;
```

## Parameters

- `attr`: The attribute of the layer for which to create a new constraint.
- `srcId`: The name of the layer that this constraint is calculated relative to.
- `srcAttr`: The attribute of `srcLayer` the constraint is calculated relative to.
- `m`: The amount to scale the value of `srcAttr`.
- `c`: The offset from the `srcAttr`.

## Return Value

A new `CAConstraint` object with the specified parameters.

## Discussion

The value for the constraint is calculated as ((`srcAttr` * scale) + offset).

## See Also

### Related Documentation

- [Core Animation Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreAnimation_guide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004514)

### Create a New Constraint

- [`init(attribute:relativeTo:attribute:offset:)`](init(attribute_relativeto_attribute_offset_)~30b75d.md) — Creates and returns an `CAConstraint` object with the specified parameters.
- [`init(attribute:relativeTo:attribute:)`](init(attribute_relativeto_attribute_)~2f0e45.md) — Creates and returns an `CAConstraint` object with the specified parameters.
- [`init(attribute:relativeTo:attribute:scale:offset:)`](init(attribute_relativeto_attribute_scale_offset_)~14b6df.md) — Returns an `CAConstraint` object with the specified parameters. Designated initializer.
