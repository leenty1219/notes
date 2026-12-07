---
title: "CAEdgeAntialiasingMask"
path: /documentation/quartzcore/caedgeantialiasingmask
url: https://developer.apple.com/documentation/quartzcore/caedgeantialiasingmask
kind: struct
module: Core Animation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# CAEdgeAntialiasingMask

*Structure*

This mask is used by the [`edgeAntialiasingMask`](calayer/edgeantialiasingmask.md) property.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
struct CAEdgeAntialiasingMask
```

## Topics

### Constants

- [`init(rawValue:)`](caedgeantialiasingmask/init(rawvalue_)~856649.md)
- [`layerLeftEdge`](caedgeantialiasingmask/layerleftedge.md)
- [`layerRightEdge`](caedgeantialiasingmask/layerrightedge.md)
- [`layerBottomEdge`](caedgeantialiasingmask/layerbottomedge.md)
- [`layerTopEdge`](caedgeantialiasingmask/layertopedge.md)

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

- [`CAAutoresizingMask`](caautoresizingmask.md) — These constants are used by the [`autoresizingMask`](calayer/autoresizingmask.md) property.
- [Action Identifiers](action-identifiers.md) — These constants are the predefined action identifiers used by [`action(forKey:)`](calayer/action(forkey_)~5dd0da.md), [`add(_:forKey:)`](calayer/add(__forkey_)~cdd812.md), [`defaultAction(forKey:)`](calayer/defaultaction(forkey_)~cfecb2....
- [Identity Transform](identity-transform.md) — Defines the identity transform matrix used by Core Animation.
- [Scaling Filters](scaling-filters.md) — These constants specify the scaling filters used by [`magnificationFilter`](calayer/magnificationfilter.md) and [`minificationFilter`](calayer/minificationfilter.md).
- [`CATransform3D`](catransform3d.md) — The standard transform matrix used throughout Core Animation.
- [`CALayer.DynamicRange`](calayer/dynamicrange.md)
