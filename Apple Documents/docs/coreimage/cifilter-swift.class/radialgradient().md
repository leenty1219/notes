---
title: "radialGradient()"
path: /documentation/coreimage/cifilter-swift.class/radialgradient()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/radialgradient()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# radialGradient()

*Type Method*

Generates a gradient that varies radially between two circles having the same center.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func radialGradient() -> any CIFilter & CIRadialGradient
```

## Return Value

The generated image.

## Mentioned in

- [Selectively Focusing on an Image](../selectively-focusing-on-an-image.md)

## Discussion

This method generates a radial-gradient image. The effect generates a color shift between the `radius0` and `radius1` properties.

The radial-gradient filter uses the following properties:

- **`center`**: A [`CGPoint`](../../corefoundation/cgpoint.md) representing the center of the effect as x and y coordinates.
- **`color0`**: A [`CIColor`](../cicolor.md) representing the first color to use in the gradient.
- **`color1`**: A [`CIColor`](../cicolor.md) representing the second color to use in the gradient.
- **`radius0`**: A `float` representing the radius of the starting circle to use in the gradient as a [`NSNumber`](../../foundation/nsnumber.md).
- **`radius1`**: A `float` representing the radius of the ending circle to use in the gradient as a [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that generates a gradient image:

```swift
func radial() -> CIImage {
    let radialGradient = CIFilter.radialGradient()
    radialGradient.center = CGPoint(x: 150, y: 150)
    radialGradient.radius0 = 5
    radialGradient.radius1 = 100
    radialGradient.color0 = CIColor(red: 246/255, green: 145/255, blue: 181/255)
    radialGradient.color1 = CIColor(red: 110/255, green: 81/255, blue: 161/255)
    return radialGradient.outputImage!
}
```

![An image that gradually changes in color from pink in the center to purple in the periphery.](https://developer.apple.com/images/com.apple.coreimage/media-3558800@2x.png)

## See Also

### Filters

- [`gaussianGradient()`](gaussiangradient().md) — Generates a gradient that varies from one color to another using a Gaussian distribution.
- [`hueSaturationValueGradient()`](huesaturationvaluegradient().md) — Generates a gradient representing a specified color space.
- [`linearGradient()`](lineargradient().md) — Generates a color gradient that varies along a linear axis between two defined endpoints.
- [`smoothLinearGradient()`](smoothlineargradient().md) — Generates a gradient that blends colors along a linear axis between two defined endpoints.
