---
title: "insertSublayer(_:above:)"
path: /documentation/quartzcore/calayer/insertsublayer(_:above:)
url: https://developer.apple.com/documentation/quartzcore/calayer/insertsublayer(_:above:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# insertSublayer(_:above:)

*Instance Method*

Inserts the specified sublayer above a different sublayer that already belongs to the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func insertSublayer(_ layer: CALayer, above sibling: CALayer?)
```

## Parameters

- `layer`: The sublayer to be inserted into the current layer.
- `sibling`: An existing sublayer in the current layer. The layer in `aLayer` is inserted after this layer in the [`sublayers`](sublayers.md) array, and thus appears in front of it visually.

## Discussion

If `sublayer` is not in the receiver’s [`sublayers`](sublayers.md) array, this method raises an exception.

## See Also

### Managing the layer hierarchy

- [`sublayers`](sublayers.md) — An array containing the layer’s sublayers.
- [`superlayer`](superlayer.md) — The superlayer of the layer.
- [`addSublayer(_:)`](addsublayer(__)~09ef71.md) — Appends the layer to the layer’s list of sublayers.
- [`removeFromSuperlayer()`](removefromsuperlayer().md) — Detaches the layer from its parent layer.
- [`insertSublayer(_:at:)`](insertsublayer(__at_)~c88716.md) — Inserts the specified layer into the receiver’s list of sublayers at the specified index.
- [`insertSublayer(_:below:)`](insertsublayer(__below_)~4638d1.md) — Inserts the specified sublayer below a different sublayer that already belongs to the receiver.
- [`replaceSublayer(_:with:)`](replacesublayer(__with_)~8ab94b.md) — Replaces the specified sublayer with a different layer object.
