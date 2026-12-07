---
title: "convertTime(_:to:)"
path: /documentation/quartzcore/calayer/converttime(_:to:)
url: https://developer.apple.com/documentation/quartzcore/calayer/converttime(_:to:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# convertTime(_:to:)

*Instance Method*

Converts the time interval from the receiver’s time space to the specified layer’s time space

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func convertTime(_ t: CFTimeInterval, to l: CALayer?) -> CFTimeInterval
```

## Parameters

- `t`: A point specifying a location in the coordinate system of `l`.
- `l`: The layer into whose time space `t` is to be converted. The receiver and `l` and must share a common parent layer.

## Return Value

The time interval converted to the time space of `layer`.

## Discussion

The following code shows the creation of two layers, `layer` and `offsetSlowMoLayer`. `offsetSlowMoLayer` has an offset time of 1 second and its [`speed`](../camediatiming/speed.md) is set to `0.5`.  The last line converts and prints a time interval of 0.5 seconds converted from the time space of `layer` to the time space of `offsetSlowMoLayer`.

```swift
let layer = CALayer()
let offsetSlowMoLayer = CALayer()
     
offsetSlowMoLayer.timeOffset = CFTimeInterval(1)
offsetSlowMoLayer.speed = 0.5
     
print(layer.convertTime(CFTimeInterval(0.5), to: offsetSlowMoLayer)) // prints 1.25
```

## See Also

### Mapping between coordinate and time spaces

- [`convert(_:from:)`](convert(__from_)-8kl76~581a5c.md) — Converts the point from the specified layer’s coordinate system to the receiver’s coordinate system.
- [`convert(_:to:)`](convert(__to_)-7dcke~2dc80b.md) — Converts the point from the receiver’s coordinate system to the specified layer’s coordinate system.
- [`convert(_:from:)`](convert(__from_)-4kx9l~3bb99e.md) — Converts the rectangle from the specified layer’s coordinate system to the receiver’s coordinate system.
- [`convert(_:to:)`](convert(__to_)-tly5~fc8709.md) — Converts the rectangle from the receiver’s coordinate system to the specified layer’s coordinate system.
- [`convertTime(_:from:)`](converttime(__from_)~fcd52d.md) — Converts the time interval from the specified layer’s time space to the receiver’s time space.
