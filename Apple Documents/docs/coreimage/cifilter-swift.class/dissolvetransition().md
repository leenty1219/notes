---
title: "dissolveTransition()"
path: /documentation/coreimage/cifilter-swift.class/dissolvetransition()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/dissolvetransition()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# dissolveTransition()

*Type Method*

Transitions between two images with a fade effect.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func dissolveTransition() -> any CIFilter & CIDissolveTransition
```

## Return Value

The transition image.

## Mentioned in

- [Customizing Image Transitions](../customizing-image-transitions.md)

## Discussion

This method applies the disintegrate transition filter to an image. The effect transitions from one image to another by using a fade effect.

The dissolve transition filter uses the following properties:

- **`inputImage`**: The starting image with the type [`CIImage`](../ciimage.md).
- **`targetImage`**: The ending image with the type [`CIImage`](../ciimage.md).
- **`time`**: A `float` representing the parametric time of the transition from start (at time 0) to end (at time 1) as an [`NSNumber`](../../foundation/nsnumber.md).

The following code creates a filter that produces a fade transition from the input image and the target image:

```swift
func dissolve(inputImage: CIImage, targetImage: CIImage) -> CIImage {
    let dissolveTransition = CIFilter.dissolveTransition()
    dissolveTransition.inputImage = inputImage
    dissolveTransition.targetImage = targetImage
    dissolveTransition.time = 0.5
    return dissolveTransition.outputImage!
}
```

![Three photographs. In the photo on the left, there are multiple small purple flowers photographed close up with good lighting, and the background has a slight blur. In the photograph on the right is a tall building with two trees directly in front of the building. In the center photo, a dissolve with mask transition filter is applied, resulting in a still photograph of the moving transition. The left photograph is overlaid on the right photo while slowly transitioning to the city image, with a slow fade of the flower image to the city image.](https://developer.apple.com/images/com.apple.coreimage/media-3616426@2x.png)

## See Also

### Filters

- [`accordionFoldTransition()`](accordionfoldtransition().md) — Transitions by folding and crossfading an image to reveal the target image.
- [`barsSwipeTransition()`](barsswipetransition().md) — Transitions between two images by removing rectangular portions of an image.
- [`copyMachineTransition()`](copymachinetransition().md) — Simulates the effect of a copy machine scanner light to transiton between two images.
- [`disintegrateWithMaskTransition()`](disintegratewithmasktransition().md) — Transitions between two images using a mask image.
- [`flashTransition()`](flashtransition().md) — Creates a flash of light to transition between two images.
- [`modTransition()`](modtransition().md) — Transitions between two images by applying irregularly shaped holes.
- [`pageCurlTransition()`](pagecurltransition().md) — Simulates the curl of a page, revealing the target image.
- [`pageCurlWithShadowTransition()`](pagecurlwithshadowtransition().md) — Simulates the curl of a page, revealing the target image with added shadow.
- [`rippleTransition()`](rippletransition().md) — Simulates a ripple in a pond to transiton from one image to another.
- [`swipeTransition()`](swipetransition().md) — Gradually transitions from one image to another with a swiping motion.
