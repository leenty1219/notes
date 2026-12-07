---
title: "convert(_:to:)"
path: /documentation/quartzcore/calayer/convert(_:to:)-7dcke
url: https://developer.apple.com/documentation/quartzcore/calayer/convert(_:to:)-7dcke
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# convert(_:to:)

*Instance Method*

Converts the point from the receiver’s coordinate system to the specified layer’s coordinate system.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func convert(_ p: CGPoint, to l: CALayer?) -> CGPoint
```

## Parameters

- `p`: A point specifying a location in the coordinate system of `l`.
- `l`: The layer into whose coordinate system `p` is to be converted. The receiver and `l` must share a common parent layer. This parameter may be `nil`.

## Return Value

The point converted to the coordinate system of `layer`.

## Discussion

If you specify `nil` for the `l` parameter, this method returns the original point added to the layer’s frame’s origin.

The following example shows code that creates two layers, `redLayer` and `yellowLayer`. `yellowLayer` is scaled so that it is half of its original size.

```swift
let layerFrame = CGRect(x: 0, y: 0, width: 640, height: 480)
     
let redLayer = CALayer()
redLayer.frame = layerFrame
redLayer.backgroundColor = UIColor.red.cgColor
     
let yellowLayer = CALayer()
yellowLayer.frame = layerFrame
yellowLayer.backgroundColor = UIColor.yellow.cgColor
yellowLayer.transform = CATransform3DMakeScale(0.5, 0.5, 1)
```

The following figure shows the two layers and an overlaid point (rendered as a blue cross) with a position of `(50.0, 50.0)` in the red layer’s coordinate system.

![Layers with different coordinate systems](https://developer.apple.com/images/com.apple.quartzcore/media-2850332@2x.png)

The following code shows how you can find the coordinates of that point in the yellow layer’s coordinate system.

```swift
let position = CGPoint(x: 50, y: 50)
print(redLayer.convert(position, to: yellowLayer))
```

## See Also

### Mapping between coordinate and time spaces

- [`convert(_:from:)`](convert(__from_)-8kl76~581a5c.md) — Converts the point from the specified layer’s coordinate system to the receiver’s coordinate system.
- [`convert(_:from:)`](convert(__from_)-4kx9l~3bb99e.md) — Converts the rectangle from the specified layer’s coordinate system to the receiver’s coordinate system.
- [`convert(_:to:)`](convert(__to_)-tly5~fc8709.md) — Converts the rectangle from the receiver’s coordinate system to the specified layer’s coordinate system.
- [`convertTime(_:from:)`](converttime(__from_)~fcd52d.md) — Converts the time interval from the specified layer’s time space to the receiver’s time space.
- [`convertTime(_:to:)`](converttime(__to_)~e2f976.md) — Converts the time interval from the receiver’s time space to the specified layer’s time space
