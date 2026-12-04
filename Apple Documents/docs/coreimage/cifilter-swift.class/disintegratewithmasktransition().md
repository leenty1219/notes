---
title: "disintegrateWithMaskTransition()"
path: /documentation/coreimage/cifilter-swift.class/disintegratewithmasktransition()
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/disintegratewithmasktransition()
kind: method
module: Core Image
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# disintegrateWithMaskTransition()

*Type Method*

Transitions between two images using a mask image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
class func disintegrateWithMaskTransition() -> any CIFilter & CIDisintegrateWithMaskTransition
```

## Return Value

The transition image.

## Discussion

This method applies the disintegrate with mask transition filter to an image. The effect transitions from one image to another using the shapes defined by the mask image.

The disintegrate with mask transition filter uses the following properties:

- **`inputImage`**: The starting image with the type [`CIImage`](../ciimage.md).
- **`targetImage`**: The ending image with the type [`CIImage`](../ciimage.md).
- **`maskImage`**: An image with the type [`CIImage`](../ciimage.md).
- **`time`**: A `float` representing the parametric time of the transition from start (at time 0) to end (at time 1) as an [`NSNumber`](../../foundation/nsnumber.md).
- **`shadowRadius`**: A `float` representing the size of the shadow as a [`NSNumber`](../../foundation/nsnumber.md).
- **`shadowDensity`**: A `float` representing the strength of the shadow as a [`NSNumber`](../../foundation/nsnumber.md).
- **`shadowOffset`**: A [`CGPoint`](../../corefoundation/cgpoint.md) representing the size of the shadow from the mask image.

The following code creates a filter that produces a transition between the input and target images starting in the area’s outline in the mask image:

```swift
func disintergrate(inputImage: CIImage, targetImage: CIImage, maskImage: CIImage) -> CIImage {
    let disintergrateTransition  = CIFilter.disintegrateWithMaskTransition()
    disintergrateTransition.inputImage = inputImage
    disintergrateTransition.targetImage = targetImage
    disintergrateTransition.maskImage = maskImage
    disintergrateTransition.time = 0.5
    disintergrateTransition.shadowRadius = 8
    disintergrateTransition.shadowDensity = 0.65
    disintergrateTransition.shadowOffset = CGPoint(x: 0, y: -1)
    return disintergrateTransition.outputImage!
}
```

![Three photographs. In the photo on the left, there are multiple small purple flowers photographed close up with good lighting, and the background has a slight blur. In the photograph on the right is a tall building with two trees directly in front of the building. In the center photo, a disintegrate with mask transition filter is applied, resulting in a still photograph of the moving transition. The left photograph is overlaid on the right photo while slowly transitioning to the city image, with a slow fade of the flower image to the city image with added brightness.](https://developer.apple.com/images/com.apple.coreimage/media-3616430@2x.png)

## See Also

### Filters

- [`accordionFoldTransition()`](accordionfoldtransition().md) — Transitions by folding and crossfading an image to reveal the target image.
- [`barsSwipeTransition()`](barsswipetransition().md) — Transitions between two images by removing rectangular portions of an image.
- [`copyMachineTransition()`](copymachinetransition().md) — Simulates the effect of a copy machine scanner light to transiton between two images.
- [`dissolveTransition()`](dissolvetransition().md) — Transitions between two images with a fade effect.
- [`flashTransition()`](flashtransition().md) — Creates a flash of light to transition between two images.
- [`modTransition()`](modtransition().md) — Transitions between two images by applying irregularly shaped holes.
- [`pageCurlTransition()`](pagecurltransition().md) — Simulates the curl of a page, revealing the target image.
- [`pageCurlWithShadowTransition()`](pagecurlwithshadowtransition().md) — Simulates the curl of a page, revealing the target image with added shadow.
- [`rippleTransition()`](rippletransition().md) — Simulates a ripple in a pond to transiton from one image to another.
- [`swipeTransition()`](swipetransition().md) — Gradually transitions from one image to another with a swiping motion.
