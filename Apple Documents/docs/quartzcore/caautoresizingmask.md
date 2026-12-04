---
title: "CAAutoresizingMask"
path: /documentation/quartzcore/caautoresizingmask
url: https://developer.apple.com/documentation/quartzcore/caautoresizingmask
kind: struct
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS"
---

# CAAutoresizingMask

*Structure*

These constants are used by the [`autoresizingMask`](calayer/autoresizingmask.md) property.

**Availability:** Mac Catalyst 13.1+, macOS

```swift
struct CAAutoresizingMask
```

## Topics

### Constants

- [`init(rawValue:)`](caautoresizingmask/init(rawvalue_)~856649.md)
- [`layerMinXMargin`](caautoresizingmask/layerminxmargin.md) — The left margin between the receiver and its superview is flexible.
- [`layerWidthSizable`](caautoresizingmask/layerwidthsizable.md) — The receiver’s width is flexible.
- [`layerMaxXMargin`](caautoresizingmask/layermaxxmargin.md) — The right margin between the receiver and its superview is flexible.
- [`layerMinYMargin`](caautoresizingmask/layerminymargin.md) — The bottom margin between the receiver and its superview is flexible.
- [`layerHeightSizable`](caautoresizingmask/layerheightsizable.md) — The receiver’s height is flexible.
- [`layerMaxYMargin`](caautoresizingmask/layermaxymargin.md) — The top margin between the receiver and its superview is flexible.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [Action Identifiers](action-identifiers.md) — These constants are the predefined action identifiers used by [`action(forKey:)`](calayer/action(forkey_)~5dd0da.md), [`add(_:forKey:)`](calayer/add(__forkey_)~cdd812.md), [`defaultAction(forKey:)`](calayer/defaultaction(forkey_)~cfecb2....
- [`CAEdgeAntialiasingMask`](caedgeantialiasingmask.md) — This mask is used by the [`edgeAntialiasingMask`](calayer/edgeantialiasingmask.md) property.
- [Identity Transform](identity-transform.md) — Defines the identity transform matrix used by Core Animation.
- [Scaling Filters](scaling-filters.md) — These constants specify the scaling filters used by [`magnificationFilter`](calayer/magnificationfilter.md) and [`minificationFilter`](calayer/minificationfilter.md).
- [`CATransform3D`](catransform3d.md) — The standard transform matrix used throughout Core Animation.
- [`CALayer.DynamicRange`](calayer/dynamicrange.md)
