---
title: "setImage(_:dirtyRect:)"
path: /documentation/coreimage/ciimageaccumulator/setimage(_:dirtyrect:)
url: https://developer.apple.com/documentation/coreimage/ciimageaccumulator/setimage(_:dirtyrect:)
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# setImage(_:dirtyRect:)

*Instance Method*

Updates an image accumulator with a subregion of an image object.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
func setImage(_ image: CIImage, dirtyRect: CGRect)
```

## Parameters

- `image`: The image object whose contents you want to assign to the image accumulator.
- `dirtyRect`: A rectangle that defines the subregion of the image object that’s changed since the last time you updated the image accumulator. You must guarantee that the new contents differ from the old only within the region specified by the this argument.

## Discussion

For additional details on using this method, see “Imaging Dynamical Systems” in [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185).

## See Also

### Setting an Image

- [`setImage(_:)`](setimage(__)~2918c0.md) — Sets the contents of the image accumulator to the contents of the specified image object.
