---
title: "insertSublayer(_:at:)"
path: /documentation/quartzcore/calayer/insertsublayer(_:at:)
url: https://developer.apple.com/documentation/quartzcore/calayer/insertsublayer(_:at:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# insertSublayer(_:at:)

*Instance Method*

Inserts the specified layer into the receiver’s list of sublayers at the specified index.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func insertSublayer(_ layer: CALayer, at idx: UInt32)
```

## Parameters

- `layer`: The sublayer to be inserted into the current layer.
- `idx`: The index at which to insert `aLayer`. This value must be a valid 0-based index into the [`sublayers`](sublayers.md) array.

## See Also

### Managing the layer hierarchy

- [`sublayers`](sublayers.md) — An array containing the layer’s sublayers.
- [`superlayer`](superlayer.md) — The superlayer of the layer.
- [`addSublayer(_:)`](addsublayer(__)~09ef71.md) — Appends the layer to the layer’s list of sublayers.
- [`removeFromSuperlayer()`](removefromsuperlayer().md) — Detaches the layer from its parent layer.
- [`insertSublayer(_:below:)`](insertsublayer(__below_)~4638d1.md) — Inserts the specified sublayer below a different sublayer that already belongs to the receiver.
- [`insertSublayer(_:above:)`](insertsublayer(__above_)~bd0fc6.md) — Inserts the specified sublayer above a different sublayer that already belongs to the receiver.
- [`replaceSublayer(_:with:)`](replacesublayer(__with_)~8ab94b.md) — Replaces the specified sublayer with a different layer object.
