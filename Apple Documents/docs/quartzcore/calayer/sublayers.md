---
title: "sublayers"
path: /documentation/quartzcore/calayer/sublayers
url: https://developer.apple.com/documentation/quartzcore/calayer/sublayers
kind: property
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# sublayers

*Instance Property*

An array containing the layer’s sublayers.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
var sublayers: [CALayer]? { get set }
```

## Discussion

The sublayers are listed in back to front order. The default value of this property is `nil`.

### Special Considerations

When setting the [`sublayers`](sublayers.md) property to an array populated with layer objects, each layer in the array must not already have a superlayer—that is, its [`superlayer`](superlayer.md) property must currently be `nil`.

## See Also

### Managing the layer hierarchy

- [`superlayer`](superlayer.md) — The superlayer of the layer.
- [`addSublayer(_:)`](addsublayer(__)~09ef71.md) — Appends the layer to the layer’s list of sublayers.
- [`removeFromSuperlayer()`](removefromsuperlayer().md) — Detaches the layer from its parent layer.
- [`insertSublayer(_:at:)`](insertsublayer(__at_)~c88716.md) — Inserts the specified layer into the receiver’s list of sublayers at the specified index.
- [`insertSublayer(_:below:)`](insertsublayer(__below_)~4638d1.md) — Inserts the specified sublayer below a different sublayer that already belongs to the receiver.
- [`insertSublayer(_:above:)`](insertsublayer(__above_)~bd0fc6.md) — Inserts the specified sublayer above a different sublayer that already belongs to the receiver.
- [`replaceSublayer(_:with:)`](replacesublayer(__with_)~8ab94b.md) — Replaces the specified sublayer with a different layer object.
