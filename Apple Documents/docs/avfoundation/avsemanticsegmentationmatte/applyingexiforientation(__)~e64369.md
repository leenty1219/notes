---
title: "applyingExifOrientation(_:)"
path: /documentation/avfoundation/avsemanticsegmentationmatte/applyingexiforientation(_:)
url: https://developer.apple.com/documentation/avfoundation/avsemanticsegmentationmatte/applyingexiforientation(_:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# applyingExifOrientation(_:)

*Instance Method*

Returns a new semantic segmentation matte instance with the specified Exif orientation applied.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func applyingExifOrientation(_ exifOrientation: CGImagePropertyOrientation) -> Self
```

## Parameters

- `exifOrientation`: A [`CGImagePropertyOrientation`](../../imageio/cgimagepropertyorientation.md) value expressing how the matte should be rotated or mirrored.

## Return Value

A new semantic segmentation matte instance.

## Discussion

This method throws an [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) if you pass an unrecognized `exifOrientation`.

## See Also

### Creating a segmentation matte

- [`init(fromImageSourceAuxiliaryDataType:dictionaryRepresentation:)`](init(fromimagesourceauxiliarydatatype_dictionaryrepresentation_)~97cb30.md) — Returns a new semantic segmentation matte instance from auxiliary image information in an image file.
- [`replacingSemanticSegmentationMatte(with:)`](replacingsemanticsegmentationmatte(with_)~ed8bbc.md) — Returns a semantic segmentation matte instance that wraps the replacement pixel buffer.
- [`dictionaryRepresentation(forAuxiliaryDataType:)`](dictionaryrepresentation(forauxiliarydatatype_)~613e0a.md) — Returns a dictionary of primitive map information to use when writing an image file with a semantic segmentation matte.
