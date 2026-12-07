---
title: "dictionaryRepresentation(forAuxiliaryDataType:)"
path: /documentation/avfoundation/avdepthdata/dictionaryrepresentation(forauxiliarydatatype:)
url: https://developer.apple.com/documentation/avfoundation/avdepthdata/dictionaryrepresentation(forauxiliarydatatype:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# dictionaryRepresentation(forAuxiliaryDataType:)

*Instance Method*

Returns a dictionary representation of the depth data suitable for writing into an image file.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
func dictionaryRepresentation(forAuxiliaryDataType outAuxDataType: AutoreleasingUnsafeMutablePointer<NSString?>?) -> [AnyHashable : Any]?
```

## Parameters

- `outAuxDataType`: On output, either [`kCGImageAuxiliaryDataTypeDisparity`](../../imageio/kcgimageauxiliarydatatypedisparity.md) or [`kCGImageAuxiliaryDataTypeDepth`](../../imageio/kcgimageauxiliarydatatypedepth.md), depending on the depth data’s type.

## Discussion

When using `CGImageDestination` functions to write depth data (along with image data) to a HEIF, JPEG, or DNG file, you can use this method to obtain a dictionary of primitive depth map information, then use the [`CGImageDestinationAddAuxiliaryDataInfo(_:_:_:)`](../../imageio/cgimagedestinationaddauxiliarydatainfo(______)~2f889b.md) function to embed that data into the output file.

## See Also

### Creating depth data

- [`init(fromDictionaryRepresentation:)`](init(fromdictionaryrepresentation_)~97c2c1.md) — Creates a depth data object from depth information such as that found in an image file.
