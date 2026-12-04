---
title: "init(attribute:relativeTo:attribute:)"
path: /documentation/quartzcore/caconstraint/init(attribute:relativeto:attribute:)
url: https://developer.apple.com/documentation/quartzcore/caconstraint/init(attribute:relativeto:attribute:)
kind: init
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS 10.5+"
---

# init(attribute:relativeTo:attribute:)

*Initializer*

Creates and returns an `CAConstraint` object with the specified parameters.

**Availability:** Mac Catalyst 13.1+, macOS 10.5+

```swift
convenience init(attribute attr: CAConstraintAttribute, relativeTo srcId: String, attribute srcAttr: CAConstraintAttribute)
```

## Parameters

- `attr`: The attribute of the layer for which to create a new constraint.
- `srcId`: The name of the layer that this constraint is calculated relative to.
- `srcAttr`: The attribute of `srcLayer` the constraint is calculated relative to.

## Return Value

A new `CAConstraint` object with the specified parameters. The scale of the constraint is set to 1.0. The offset of the constraint is set to 0.0.

## Discussion

The value for the constraint is calculated is `srcAttr`.

## See Also

### Create a New Constraint

- [`init(attribute:relativeTo:attribute:offset:)`](init(attribute_relativeto_attribute_offset_)~30b75d.md) — Creates and returns an `CAConstraint` object with the specified parameters.
- [`init(attribute:relativeTo:attribute:scale:offset:)`](init(attribute_relativeto_attribute_scale_offset_)~14b6df.md) — Returns an `CAConstraint` object with the specified parameters. Designated initializer.
