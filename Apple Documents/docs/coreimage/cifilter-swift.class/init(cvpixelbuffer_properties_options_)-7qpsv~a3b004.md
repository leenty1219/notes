---
title: "init(CVPixelBuffer:properties:options:)"
path: /documentation/coreimage/cifilter-swift.class/init(cvpixelbuffer:properties:options:)-7qpsv
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/init(cvpixelbuffer:properties:options:)-7qpsv
kind: init
module: Core Image
platforms: "iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.12+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# init(CVPixelBuffer:properties:options:)

*Initializer*

Creates a filter from a Core Video pixel buffer.

**Availability:** iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.12+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
init!(CVPixelBuffer pixelBuffer: CVPixelBuffer!, properties: [AnyHashable : Any]!, options: [CIRAWFilterOption : Any]! = [:])
```

## Parameters

- `pixelBuffer`: CVPixelBufferRef with one of the following RAW pixel format types:

  [`kCVPixelFormatType_14Bayer_GRBG`](../../corevideo/kcvpixelformattype_14bayer_grbg.md)

  [`kCVPixelFormatType_14Bayer_RGGB`](../../corevideo/kcvpixelformattype_14bayer_rggb.md)

  [`kCVPixelFormatType_14Bayer_BGGR`](../../corevideo/kcvpixelformattype_14bayer_bggr.md)

  [`kCVPixelFormatType_14Bayer_GBRG`](../../corevideo/kcvpixelformattype_14bayer_gbrg.md)
- `properties`: A properties dictionary. Defines the properties of the pixel buffer.
- `options`: An options dictionary.  You can pass any of the keys defined in [RAW Image Options](../raw-image-options.md).

## Return Value

A [`CIFilter`](../cifilter-swift.class.md) object.

## Discussion

The first step when working with RAW images in Core Image is to process the image using either [`init(imageData:options:)`](init(imagedata_options_)~871a42.md) or [`init(imageURL:options:)`](init(imageurl_options_)~245bf1.md). These initializers create a [`CIFilter`](../cifilter-swift.class.md) object with an [`outputImage`](outputimage.md) which is a [`CIImage`](../ciimage.md) representation of the supplied RAW image.

> **Important**
>
>  Core Image doesn’t process the supplied RAW image until the filter’s [`outputImage`](outputimage.md) is rendered. For this reason, if you supply this initializer with a RAW image of an unsupported format, the filter object will be initialized but its [`outputImage`](outputimage.md) will be nil.

## See Also

### Deprecated

- [`init(imageData:options:)`](init(imagedata_options_)~871a42.md) — Creates a filter that allows the processing of RAW images. *(deprecated)*
- [`init(imageURL:options:)`](init(imageurl_options_)~245bf1.md) — Creates a filter that allows the processing of RAW images. *(deprecated)*
- [`CIRAWFilterOption`](../cirawfilteroption.md) *(deprecated)*
- [`serializedXMP(from:inputImageExtent:)`](serializedxmp(from_inputimageextent_)~2423fc.md) — Serializes filter parameters into XMP form that is suitable for embedding in an image. *(deprecated)*
- [`filterArray(fromSerializedXMP:inputImageExtent:error:)`](filterarray(fromserializedxmp_inputimageextent_error_)~51924a.md) — Returns an array of filter objects de-serialized from XMP data. *(deprecated)*
- [`supportedRawCameraModels()`](supportedrawcameramodels().md) *(deprecated)*
