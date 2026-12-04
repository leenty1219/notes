---
title: "layerWillDraw(_:)"
path: /documentation/quartzcore/calayerdelegate/layerwilldraw(_:)
url: https://developer.apple.com/documentation/quartzcore/calayerdelegate/layerwilldraw(_:)
kind: method
module: Core Animation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# layerWillDraw(_:)

*Instance Method*

Notifies the delegate of an imminent draw.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
optional func layerWillDraw(_ layer: CALayer)
```

## Parameters

- `layer`: The layer whose contents will be drawn.

## Discussion

The [`layerWillDraw(_:)`](layerwilldraw(__)~68e26b.md) method is called before [`draw(_:in:)`](draw(__in_)~38d64b.md). You can use this method to configure any layer state affecting contents prior to [`draw(_:in:)`](draw(__in_)~38d64b.md) such as [`contentsFormat`](../calayer/contentsformat.md) and [`isOpaque`](../calayer/isopaque.md).

> **Important**
>
>  This method is not called if the delegate implements [`display(_:)`](display(__)~e12f83.md).

## See Also

### Providing the Layer’s Content

- [`display(_:)`](display(__)~e12f83.md) — Tells the delegate to implement the display process.
- [`draw(_:in:)`](draw(__in_)~38d64b.md) — Tells the delegate to implement the display process using the layer’s context.
