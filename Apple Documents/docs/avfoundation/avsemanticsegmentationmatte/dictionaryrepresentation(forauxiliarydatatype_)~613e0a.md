---
title: "dictionaryRepresentation(forAuxiliaryDataType:)"
path: /documentation/avfoundation/avsemanticsegmentationmatte/dictionaryrepresentation(forauxiliarydatatype:)
url: https://developer.apple.com/documentation/avfoundation/avsemanticsegmentationmatte/dictionaryrepresentation(forauxiliarydatatype:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# dictionaryRepresentation(forAuxiliaryDataType:)

*Instance Method*

Returns a dictionary of primitive map information to use when writing an image file with a semantic segmentation matte.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func dictionaryRepresentation(forAuxiliaryDataType outAuxDataType: AutoreleasingUnsafeMutablePointer<NSString?>?) -> [AnyHashable : Any]?
```

## Parameters

- `outAuxDataType`: On output, the auxiliary data type to be used when calling the ImageIO framework’s [`CGImageDestinationAddAuxiliaryDataInfo(_:_:_:)`](../../imageio/cgimagedestinationaddauxiliarydatainfo(______)~2f889b.md) function. Currently supported auxiliary data types are enumerated in `CGImageProperties`.

## Return Value

A dictionary of `CGImageDestination`-compatible semantic segmentation matte information, or `nil` if the auxiliary data type is unsupported.

## See Also

### Creating a segmentation matte

- [`init(fromImageSourceAuxiliaryDataType:dictionaryRepresentation:)`](init(fromimagesourceauxiliarydatatype_dictionaryrepresentation_)~97cb30.md) — Returns a new semantic segmentation matte instance from auxiliary image information in an image file.
- [`replacingSemanticSegmentationMatte(with:)`](replacingsemanticsegmentationmatte(with_)~ed8bbc.md) — Returns a semantic segmentation matte instance that wraps the replacement pixel buffer.
- [`applyingExifOrientation(_:)`](applyingexiforientation(__)~e64369.md) — Returns a new semantic segmentation matte instance with the specified Exif orientation applied.
