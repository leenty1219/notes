---
title: "replacingSemanticSegmentationMatte(with:)"
path: /documentation/avfoundation/avsemanticsegmentationmatte/replacingsemanticsegmentationmatte(with:)
url: https://developer.apple.com/documentation/avfoundation/avsemanticsegmentationmatte/replacingsemanticsegmentationmatte(with:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# replacingSemanticSegmentationMatte(with:)

*Instance Method*

Returns a semantic segmentation matte instance that wraps the replacement pixel buffer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func replacingSemanticSegmentationMatte(with pixelBuffer: CVPixelBuffer) throws -> Self
```

## Parameters

- `pixelBuffer`: A pixel buffer containing a semantic segmentation matting image, represented as [`kCVPixelFormatType_OneComponent8`](../../corevideo/kcvpixelformattype_onecomponent8.md) with a [`kCVImageBufferTransferFunction_Linear`](../../corevideo/kcvimagebuffertransferfunction_linear.md) transfer function.

## Return Value

A new semantic segmentation matte instance, or `nil` if the pixel buffer is malformed.

## Discussion

When applying complex edits to media containing a semantic segmentation matte, you may create a derivative matte with arbitrary transforms applied to it. You can then use this method to create a new semantic segmentation matte instance.

## See Also

### Creating a segmentation matte

- [`init(fromImageSourceAuxiliaryDataType:dictionaryRepresentation:)`](init(fromimagesourceauxiliarydatatype_dictionaryrepresentation_)~97cb30.md) — Returns a new semantic segmentation matte instance from auxiliary image information in an image file.
- [`applyingExifOrientation(_:)`](applyingexiforientation(__)~e64369.md) — Returns a new semantic segmentation matte instance with the specified Exif orientation applied.
- [`dictionaryRepresentation(forAuxiliaryDataType:)`](dictionaryrepresentation(forauxiliarydatatype_)~613e0a.md) — Returns a dictionary of primitive map information to use when writing an image file with a semantic segmentation matte.
