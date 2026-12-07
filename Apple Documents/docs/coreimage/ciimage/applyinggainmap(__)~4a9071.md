---
title: "applyingGainMap(_:)"
path: /documentation/coreimage/ciimage/applyinggainmap(_:)
url: https://developer.apple.com/documentation/coreimage/ciimage/applyinggainmap(_:)
kind: method
module: Core Image
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+"
---

# applyingGainMap(_:)

*Instance Method*

Create an image that applies a gain map Core Image image to the received Core Image image.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+

```swift
func applyingGainMap(_ gainmap: CIImage) -> CIImage
```

## Return Value

 An autoreleased [`CIImage`](../ciimage.md) instance or the received image.

## Discussion

The gain map image can be obtained by creating a [`CIImage`](../ciimage.md) instance from `NSURL`/`NSData` and setting the [`auxiliaryHDRGainMap`](../ciimageoption/auxiliaryhdrgainmap.md) option set to `@YES`.

If the gain map [`CIImage`](../ciimage.md) instance doesn’t have the needed [`properties`](properties.md) metadata, the received image will be returned as-is.

## See Also

### Instance Methods

- [`applyingGainMap(_:headroom:)`](applyinggainmap(__headroom_)~0da236.md) — Create an image that applies a gain map Core Image image with a specified headroom to the received Core Image image.
