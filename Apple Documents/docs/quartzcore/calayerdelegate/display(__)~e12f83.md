---
title: "display(_:)"
path: /documentation/quartzcore/calayerdelegate/display(_:)
url: https://developer.apple.com/documentation/quartzcore/calayerdelegate/display(_:)
kind: method
module: Core Animation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# display(_:)

*Instance Method*

Tells the delegate to implement the display process.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
optional func display(_ layer: CALayer)
```

## Parameters

- `layer`: The layer whose contents need updating.

## Discussion

The [`display(_:)`](display(__)~e12f83.md) delegate method is called when the layer is marked for its content to be reloaded, typically initiated by the [`setNeedsDisplay()`](../calayer/setneedsdisplay().md) method. The typical technique for updating is to set the layer’s `contents` property.

The following code shows how you can create a class named `LayerDelegate` that implements [`CALayerDelegate`](../calayerdelegate.md) and sets it as a layer’s (named `sublayer`) delegate. When [`setNeedsDisplay()`](../calayer/setneedsdisplay().md) is called on `sublayer`, the delegate’s [`display(_:)`](display(__)~e12f83.md) replaces its contents with a specified image.

```swift
let delegate = LayerDelegate()
     
lazy var sublayer: CALayer = {
    let layer = CALayer()
    
    layer.delegate = self.delegate
    
    return layer
}()
     
// When `sublayer.setNeedsDisplay()` is called, `sublayer.contents` are updated.
     
class LayerDelegate: NSObject, CALayerDelegate {
    func display(_ layer: CALayer) {
        layer.contents = UIImage(named: "rabbit.png")?.cgImage
    }
}
```

## See Also

### Providing the Layer’s Content

- [`draw(_:in:)`](draw(__in_)~38d64b.md) — Tells the delegate to implement the display process using the layer’s context.
- [`layerWillDraw(_:)`](layerwilldraw(__)~68e26b.md) — Notifies the delegate of an imminent draw.
