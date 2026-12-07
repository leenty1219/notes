---
title: "addSublayer(_:)"
path: /documentation/quartzcore/calayer/addsublayer(_:)
url: https://developer.apple.com/documentation/quartzcore/calayer/addsublayer(_:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# addSublayer(_:)

*Instance Method*

Appends the layer to the layer’s list of sublayers.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func addSublayer(_ layer: CALayer)
```

## Parameters

- `layer`: The layer to be added.

## Discussion

If the array in the sublayers property is `nil`, calling this method creates an array for that property and adds the specified layer to it.

## See Also

### Managing the layer hierarchy

- [`sublayers`](sublayers.md) — An array containing the layer’s sublayers.
- [`superlayer`](superlayer.md) — The superlayer of the layer.
- [`removeFromSuperlayer()`](removefromsuperlayer().md) — Detaches the layer from its parent layer.
- [`insertSublayer(_:at:)`](insertsublayer(__at_)~c88716.md) — Inserts the specified layer into the receiver’s list of sublayers at the specified index.
- [`insertSublayer(_:below:)`](insertsublayer(__below_)~4638d1.md) — Inserts the specified sublayer below a different sublayer that already belongs to the receiver.
- [`insertSublayer(_:above:)`](insertsublayer(__above_)~bd0fc6.md) — Inserts the specified sublayer above a different sublayer that already belongs to the receiver.
- [`replaceSublayer(_:with:)`](replacesublayer(__with_)~8ab94b.md) — Replaces the specified sublayer with a different layer object.
