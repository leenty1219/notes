---
title: "init(imageData:options:)"
path: /documentation/coreimage/cifilter-swift.class/init(imagedata:options:)
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/init(imagedata:options:)
kind: init
module: Core Image
platforms: "iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.5+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# init(imageData:options:)

*Initializer*

Creates a filter that allows the processing of RAW images.

**Availability:** iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.5+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
init!(imageData data: Data!, options: [CIRAWFilterOption : Any]! = [:])
```

## Parameters

- `data`: The RAW image data to initialize the object with.
- `options`: An options dictionary.

## Return Value

A [`CIFilter`](../cifilter-swift.class.md) object.

## Discussion

You can pass any of the keys defined in [RAW Image Options](../raw-image-options.md) along with the appropriate value in `options`. You should provide a source type identifier hint key ([`kCGImageSourceTypeIdentifierHint`](../../imageio/kcgimagesourcetypeidentifierhint.md)) and the appropriate source type value to help the decoder determine the file type. Otherwise it’s possible to obtain incorrect results.

The first step when working with RAW images in Core Image is to process the image using either [`init(imageData:options:)`](init(imagedata_options_)~871a42.md) or [`init(imageURL:options:)`](init(imageurl_options_)~245bf1.md). These initializers create a [`CIFilter`](../cifilter-swift.class.md) object with an [`outputImage`](outputimage.md) which is a [`CIImage`](../ciimage.md) representation of the supplied RAW image. You can process After calling this method, the [`CIFilter`](../cifilter-swift.class.md) object returns a [`CIImage`](../ciimage.md) object that’s properly processed similar to images retrieved using the `outputImage` key.

> **Important**
>
>  Core Image doesn’t process the supplied RAW image until the filter’s [`outputImage`](outputimage.md) is rendered. For this reason, if you supply this initializer with a RAW image of an unsupported format, the filter object will be initialized but its [`outputImage`](outputimage.md) will be `nil`.

## See Also

### Deprecated

- [`init(CVPixelBuffer:properties:options:)`](init(cvpixelbuffer_properties_options_)-7qpsv~a3b004.md) — Creates a filter from a Core Video pixel buffer. *(deprecated)*
- [`init(imageURL:options:)`](init(imageurl_options_)~245bf1.md) — Creates a filter that allows the processing of RAW images. *(deprecated)*
- [`CIRAWFilterOption`](../cirawfilteroption.md) *(deprecated)*
- [`serializedXMP(from:inputImageExtent:)`](serializedxmp(from_inputimageextent_)~2423fc.md) — Serializes filter parameters into XMP form that is suitable for embedding in an image. *(deprecated)*
- [`filterArray(fromSerializedXMP:inputImageExtent:error:)`](filterarray(fromserializedxmp_inputimageextent_error_)~51924a.md) — Returns an array of filter objects de-serialized from XMP data. *(deprecated)*
- [`supportedRawCameraModels()`](supportedrawcameramodels().md) *(deprecated)*
