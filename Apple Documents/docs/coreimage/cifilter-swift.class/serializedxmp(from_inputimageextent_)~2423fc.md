---
title: "serializedXMP(from:inputImageExtent:)"
path: /documentation/coreimage/cifilter-swift.class/serializedxmp(from:inputimageextent:)
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/serializedxmp(from:inputimageextent:)
kind: method
module: Core Image
platforms: "iOS 6.0+ (deprecated 17.0), iPadOS 6.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.9+ (deprecated 14.0), tvOS (deprecated 17.0), visionOS 1.0+ (deprecated 1.0)"
---

# serializedXMP(from:inputImageExtent:)

*Type Method*

Serializes filter parameters into XMP form that is suitable for embedding in an image.

**Availability:** iOS 6.0+ (deprecated 17.0), iPadOS 6.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.9+ (deprecated 14.0), tvOS (deprecated 17.0), visionOS 1.0+ (deprecated 1.0)

```swift
class func serializedXMP(from filters: [CIFilter], inputImageExtent extent: CGRect) -> Data?
```

## Parameters

- `filters`: The array of filters to serialize. See Discussion for the filters that can be serialized.
- `extent`: The extent of the input image to the filter.

## Discussion

At this time the only filters classes that can be serialized using this method are, CIAffineTransform, CICrop, and the filters returned by the [`CIImage`](../ciimage.md) methods [`autoAdjustmentFilters()`](../ciimage/autoadjustmentfilters().md) and [`autoAdjustmentFilters(options:)`](../ciimage/autoadjustmentfilters(options_)~5080ce.md). The parameters of other filter classes will not be serialized.

## See Also

### Deprecated

- [`init(CVPixelBuffer:properties:options:)`](init(cvpixelbuffer_properties_options_)-7qpsv~a3b004.md) — Creates a filter from a Core Video pixel buffer. *(deprecated)*
- [`init(imageData:options:)`](init(imagedata_options_)~871a42.md) — Creates a filter that allows the processing of RAW images. *(deprecated)*
- [`init(imageURL:options:)`](init(imageurl_options_)~245bf1.md) — Creates a filter that allows the processing of RAW images. *(deprecated)*
- [`CIRAWFilterOption`](../cirawfilteroption.md) *(deprecated)*
- [`filterArray(fromSerializedXMP:inputImageExtent:error:)`](filterarray(fromserializedxmp_inputimageextent_error_)~51924a.md) — Returns an array of filter objects de-serialized from XMP data. *(deprecated)*
- [`supportedRawCameraModels()`](supportedrawcameramodels().md) *(deprecated)*
