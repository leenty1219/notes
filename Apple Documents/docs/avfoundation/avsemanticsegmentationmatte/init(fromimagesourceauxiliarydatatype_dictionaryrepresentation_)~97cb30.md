---
title: "init(fromImageSourceAuxiliaryDataType:dictionaryRepresentation:)"
path: /documentation/avfoundation/avsemanticsegmentationmatte/init(fromimagesourceauxiliarydatatype:dictionaryrepresentation:)
url: https://developer.apple.com/documentation/avfoundation/avsemanticsegmentationmatte/init(fromimagesourceauxiliarydatatype:dictionaryrepresentation:)
kind: init
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(fromImageSourceAuxiliaryDataType:dictionaryRepresentation:)

*Initializer*

Returns a new semantic segmentation matte instance from auxiliary image information in an image file.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
convenience init(fromImageSourceAuxiliaryDataType imageSourceAuxiliaryDataType: CFString, dictionaryRepresentation imageSourceAuxiliaryDataInfoDictionary: [AnyHashable : Any]) throws
```

## Parameters

- `imageSourceAuxiliaryDataType`: The `kCGImageAuxiliaryDataType` constants corresponding to the semantic segmentation matte being created (see `CGImageProperties`).
- `imageSourceAuxiliaryDataInfoDictionary`: A dictionary of primitive semantic segmentation matte information obtained from [`CGImageSourceCopyAuxiliaryDataInfoAtIndex(_:_:_:)`](../../imageio/cgimagesourcecopyauxiliarydatainfoatindex(______)~e29dff.md).

## Return Value

A new semantic segmentation matte instance, or `nil` if the auxiliary data info dictionary is malformed.

## See Also

### Creating a segmentation matte

- [`replacingSemanticSegmentationMatte(with:)`](replacingsemanticsegmentationmatte(with_)~ed8bbc.md) — Returns a semantic segmentation matte instance that wraps the replacement pixel buffer.
- [`applyingExifOrientation(_:)`](applyingexiforientation(__)~e64369.md) — Returns a new semantic segmentation matte instance with the specified Exif orientation applied.
- [`dictionaryRepresentation(forAuxiliaryDataType:)`](dictionaryrepresentation(forauxiliarydatatype_)~613e0a.md) — Returns a dictionary of primitive map information to use when writing an image file with a semantic segmentation matte.
