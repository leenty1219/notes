---
title: "apply(tiledExtent:inputs:arguments:)"
path: /documentation/coreimage/ciimageprocessorkernel/apply(tiledextent:inputs:arguments:)
url: https://developer.apple.com/documentation/coreimage/ciimageprocessorkernel/apply(tiledextent:inputs:arguments:)
kind: method
module: Core Image
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# apply(tiledExtent:inputs:arguments:)

*Type Method*

Call this method on your Core Image Processor Kernel subclass to create a new image based on an array of tile extents that together cover the output.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
class func apply(tiledExtent tileExtents: [CIVector], inputs: [CIImage]?, arguments args: [String : Any]?) throws -> CIImage
```

## Parameters

- `tileExtents`: The array of bounding rectangles that the `CIImageProcessorKernel` can produce. Each rectangle in the array is an object created using `/CIVector/vectorWithCGRect:` This method will return `CIImage.emptyImage` if the rectangles in the array have gaps or overlaps.
- `inputs`: An array of [`CIImage`](../ciimage.md) objects to use as input.

## Return Value

 An autoreleased [`CIImage`](../ciimage.md)

## Discussion

Each tile is a CGRect encoded as a CIVector using +[CIVector vectorWithCGRect:]. The overall output extent is computed as the union of all tile extents.

This method will return `nil` and an error if:

- calling [`outputFormat`](outputformat.md) on your subclass returns an unsupported format.
- calling [`formatForInput(at:)`](formatforinput(at_)~d4d0b0.md) on your subclass returns an unsupported format.
- your subclass does not implement [`process(with:arguments:output:)`](process(with_arguments_output_)~6a4d3d.md)
