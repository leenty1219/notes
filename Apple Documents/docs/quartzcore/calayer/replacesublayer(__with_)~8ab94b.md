---
title: "replaceSublayer(_:with:)"
path: /documentation/quartzcore/calayer/replacesublayer(_:with:)
url: https://developer.apple.com/documentation/quartzcore/calayer/replacesublayer(_:with:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# replaceSublayer(_:with:)

*Instance Method*

Replaces the specified sublayer with a different layer object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func replaceSublayer(_ oldLayer: CALayer, with newLayer: CALayer)
```

## Parameters

- `oldLayer`: The layer to be replaced.
- `newLayer`: The layer with which to replace `oldLayer`.

## Discussion

If `oldLayer` is not in the receiver’s [`sublayers`](sublayers.md) array, the behavior of this method is undefined.

## See Also

### Managing the layer hierarchy

- [`sublayers`](sublayers.md) — An array containing the layer’s sublayers.
- [`superlayer`](superlayer.md) — The superlayer of the layer.
- [`addSublayer(_:)`](addsublayer(__)~09ef71.md) — Appends the layer to the layer’s list of sublayers.
- [`removeFromSuperlayer()`](removefromsuperlayer().md) — Detaches the layer from its parent layer.
- [`insertSublayer(_:at:)`](insertsublayer(__at_)~c88716.md) — Inserts the specified layer into the receiver’s list of sublayers at the specified index.
- [`insertSublayer(_:below:)`](insertsublayer(__below_)~4638d1.md) — Inserts the specified sublayer below a different sublayer that already belongs to the receiver.
- [`insertSublayer(_:above:)`](insertsublayer(__above_)~bd0fc6.md) — Inserts the specified sublayer above a different sublayer that already belongs to the receiver.
