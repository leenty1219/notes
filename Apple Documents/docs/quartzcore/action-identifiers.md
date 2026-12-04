---
title: "Action Identifiers"
path: /documentation/quartzcore/action-identifiers
url: https://developer.apple.com/documentation/quartzcore/action-identifiers
kind: collectionGroup
module: Core Animation
---

# Action Identifiers

*API Collection*

These constants are the predefined action identifiers used by [`action(forKey:)`](calayer/action(forkey_)~5dd0da.md), [`add(_:forKey:)`](calayer/add(__forkey_)~cdd812.md), [`defaultAction(forKey:)`](calayer/defaultaction(forkey_)~cfecb2.md), [`removeAnimation(forKey:)`](calayer/removeanimation(forkey_)~eb6389.md), Layer Filters, and the [`CAAction`](caaction.md) protocol method [`run(forKey:object:arguments:)`](caaction/run(forkey_object_arguments_)~10e989.md).

## Topics

### Constants

- [`kCAOnOrderIn`](kcaonorderin.md) — The identifier that represents the action taken when a layer becomes visible, either as a result being inserted into the visible layer hierarchy or the layer is no longer set as hidden.
- [`kCAOnOrderOut`](kcaonorderout.md) — The identifier that represents the action taken when the layer is removed from the layer hierarchy or is hidden.
- [`kCATransition`](kcatransition.md) — The identifier that represents a transition animation.

## See Also

### Constants

- [`CAAutoresizingMask`](caautoresizingmask.md) — These constants are used by the [`autoresizingMask`](calayer/autoresizingmask.md) property.
- [`CAEdgeAntialiasingMask`](caedgeantialiasingmask.md) — This mask is used by the [`edgeAntialiasingMask`](calayer/edgeantialiasingmask.md) property.
- [Identity Transform](identity-transform.md) — Defines the identity transform matrix used by Core Animation.
- [Scaling Filters](scaling-filters.md) — These constants specify the scaling filters used by [`magnificationFilter`](calayer/magnificationfilter.md) and [`minificationFilter`](calayer/minificationfilter.md).
- [`CATransform3D`](catransform3d.md) — The standard transform matrix used throughout Core Animation.
- [`CALayer.DynamicRange`](calayer/dynamicrange.md)
