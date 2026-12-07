---
title: "filterArray(fromSerializedXMP:inputImageExtent:error:)"
path: /documentation/coreimage/cifilter-swift.class/filterarray(fromserializedxmp:inputimageextent:error:)
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/filterarray(fromserializedxmp:inputimageextent:error:)
kind: method
module: Core Image
platforms: "iOS 6.0+ (deprecated 17.0), iPadOS 6.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.9+ (deprecated 14.0), tvOS (deprecated 17.0), visionOS 1.0+ (deprecated 1.0)"
---

# filterArray(fromSerializedXMP:inputImageExtent:error:)

*Type Method*

Returns an array of filter objects de-serialized from XMP data.

**Availability:** iOS 6.0+ (deprecated 17.0), iPadOS 6.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.9+ (deprecated 14.0), tvOS (deprecated 17.0), visionOS 1.0+ (deprecated 1.0)

```swift
class func filterArray(fromSerializedXMP xmpData: Data, inputImageExtent extent: CGRect, error outError: NSErrorPointer) -> [CIFilter]
```

## Parameters

- `xmpData`: The XMP data created previously by calling [`serializedXMP(from:inputImageExtent:)`](serializedxmp(from_inputimageextent_)~2423fc.md).
- `extent`: The extent of the image from which the XMP data was extracted.
- `outError`: The address of an `NSError` object for receiving errors, otherwise `nil`.

## See Also

### Deprecated

- [`init(CVPixelBuffer:properties:options:)`](init(cvpixelbuffer_properties_options_)-7qpsv~a3b004.md) — Creates a filter from a Core Video pixel buffer. *(deprecated)*
- [`init(imageData:options:)`](init(imagedata_options_)~871a42.md) — Creates a filter that allows the processing of RAW images. *(deprecated)*
- [`init(imageURL:options:)`](init(imageurl_options_)~245bf1.md) — Creates a filter that allows the processing of RAW images. *(deprecated)*
- [`CIRAWFilterOption`](../cirawfilteroption.md) *(deprecated)*
- [`serializedXMP(from:inputImageExtent:)`](serializedxmp(from_inputimageextent_)~2423fc.md) — Serializes filter parameters into XMP form that is suitable for embedding in an image. *(deprecated)*
- [`supportedRawCameraModels()`](supportedrawcameramodels().md) *(deprecated)*
