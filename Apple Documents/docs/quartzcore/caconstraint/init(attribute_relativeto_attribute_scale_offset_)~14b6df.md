---
title: "init(attribute:relativeTo:attribute:scale:offset:)"
path: /documentation/quartzcore/caconstraint/init(attribute:relativeto:attribute:scale:offset:)
url: https://developer.apple.com/documentation/quartzcore/caconstraint/init(attribute:relativeto:attribute:scale:offset:)
kind: init
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS 10.5+"
---

# init(attribute:relativeTo:attribute:scale:offset:)

*Initializer*

Returns an `CAConstraint` object with the specified parameters. Designated initializer.

**Availability:** Mac Catalyst 13.1+, macOS 10.5+

```swift
init(attribute attr: CAConstraintAttribute, relativeTo srcId: String, attribute srcAttr: CAConstraintAttribute, scale m: CGFloat, offset c: CGFloat)
```

## Parameters

- `attr`: The attribute of the layer for which to create a new constraint.
- `srcId`: The name of the layer that this constraint is calculated relative to.
- `srcAttr`: The attribute of `srcLayer` the constraint is calculated relative to.
- `m`: The amount to scale the value of `srcAttr`.
- `c`: The offset added to the value of `srcAttr`.

## Return Value

An initialized constraint object using the specified parameters.

## Discussion

The value for the constraint is calculated as (`srcAttr` * `scale`) + `offset`).

## See Also

### Create a New Constraint

- [`init(attribute:relativeTo:attribute:offset:)`](init(attribute_relativeto_attribute_offset_)~30b75d.md) — Creates and returns an `CAConstraint` object with the specified parameters.
- [`init(attribute:relativeTo:attribute:)`](init(attribute_relativeto_attribute_)~2f0e45.md) — Creates and returns an `CAConstraint` object with the specified parameters.
