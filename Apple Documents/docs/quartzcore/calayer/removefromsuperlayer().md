---
title: "removeFromSuperlayer()"
path: /documentation/quartzcore/calayer/removefromsuperlayer()
url: https://developer.apple.com/documentation/quartzcore/calayer/removefromsuperlayer()
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# removeFromSuperlayer()

*Instance Method*

Detaches the layer from its parent layer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func removeFromSuperlayer()
```

## Discussion

You can use this method to remove a layer (and all of its sublayers) from a layer hierarchy. This method updates both the superlayer’s list of sublayers and sets this layer’s [`superlayer`](superlayer.md) property to `nil`.

## See Also

### Managing the layer hierarchy

- [`sublayers`](sublayers.md) — An array containing the layer’s sublayers.
- [`superlayer`](superlayer.md) — The superlayer of the layer.
- [`addSublayer(_:)`](addsublayer(__)~09ef71.md) — Appends the layer to the layer’s list of sublayers.
- [`insertSublayer(_:at:)`](insertsublayer(__at_)~c88716.md) — Inserts the specified layer into the receiver’s list of sublayers at the specified index.
- [`insertSublayer(_:below:)`](insertsublayer(__below_)~4638d1.md) — Inserts the specified sublayer below a different sublayer that already belongs to the receiver.
- [`insertSublayer(_:above:)`](insertsublayer(__above_)~bd0fc6.md) — Inserts the specified sublayer above a different sublayer that already belongs to the receiver.
- [`replaceSublayer(_:with:)`](replacesublayer(__with_)~8ab94b.md) — Replaces the specified sublayer with a different layer object.
