---
title: "CALayerContentsGravity"
path: /documentation/quartzcore/calayercontentsgravity
url: https://developer.apple.com/documentation/quartzcore/calayercontentsgravity
kind: struct
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CALayerContentsGravity

*Structure*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
struct CALayerContentsGravity
```

## Topics

### Initializers

- [`init(rawValue:)`](calayercontentsgravity/init(rawvalue_)~856649.md)

### Type Properties

- [`bottom`](calayercontentsgravity/bottom.md) — The content is horizontally centered at the bottom-edge of the bounds rectangle.
- [`bottomLeft`](calayercontentsgravity/bottomleft.md) — The content is positioned in the bottom-left corner of the bounds rectangle.
- [`bottomRight`](calayercontentsgravity/bottomright.md) — The content is positioned in the bottom-right corner of the bounds rectangle.
- [`center`](calayercontentsgravity/center.md) — The content is horizontally and vertically centered in the bounds rectangle.
- [`left`](calayercontentsgravity/left.md) — The content is vertically centered at the left-edge of the bounds rectangle.
- [`resize`](calayercontentsgravity/resize.md) — The content is resized to fit the entire bounds rectangle.
- [`resizeAspect`](calayercontentsgravity/resizeaspect.md) — The content is resized to fit the bounds rectangle, preserving the aspect of the content. If the content does not completely fill the bounds rectangle, the content is centered in the partial axis.
- [`resizeAspectFill`](calayercontentsgravity/resizeaspectfill.md) — The content is resized to completely fill the bounds rectangle, while still preserving the aspect of the content. The content is centered in the axis it exceeds.
- [`right`](calayercontentsgravity/right.md) — The content is vertically centered at the right-edge of the bounds rectangle.
- [`top`](calayercontentsgravity/top.md) — The content is horizontally centered at the top-edge of the bounds rectangle.
- [`topLeft`](calayercontentsgravity/topleft.md) — The content is positioned in the top-left corner of the bounds rectangle.
- [`topRight`](calayercontentsgravity/topright.md) — The content is positioned in the top-right corner of the bounds rectangle.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CAAnimationCalculationMode`](caanimationcalculationmode.md)
- [`CAAnimationRotationMode`](caanimationrotationmode.md)
- [`CAEmitterLayerEmitterMode`](caemitterlayeremittermode.md)
- [`CAEmitterLayerEmitterShape`](caemitterlayeremittershape.md)
- [`CAEmitterLayerRenderMode`](caemitterlayerrendermode.md)
- [`CAGradientLayerType`](cagradientlayertype.md)
- [`CALayerContentsFilter`](calayercontentsfilter.md)
- [`CALayerContentsFormat`](calayercontentsformat.md)
- [`CALayerCornerCurve`](calayercornercurve.md)
- [`CAMediaTimingFillMode`](camediatimingfillmode.md)
- [`CAMediaTimingFunctionName`](camediatimingfunctionname.md)
- [`CAScrollLayerScrollMode`](cascrolllayerscrollmode.md)
- [`CAShapeLayerFillRule`](cashapelayerfillrule.md)
- [`CAShapeLayerLineCap`](cashapelayerlinecap.md)
- [`CAShapeLayerLineJoin`](cashapelayerlinejoin.md)
