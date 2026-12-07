---
title: "init(imageURL:options:)"
path: /documentation/coreimage/cifilter-swift.class/init(imageurl:options:)
url: https://developer.apple.com/documentation/coreimage/cifilter-swift.class/init(imageurl:options:)
kind: init
module: Core Image
platforms: "iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.5+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# init(imageURL:options:)

*Initializer*

Creates a filter that allows the processing of RAW images.

**Availability:** iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.5+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
init!(imageURL url: URL!, options: [CIRAWFilterOption : Any]! = [:])
```

## Parameters

- `url`: The location of a RAW image file.
- `options`: An options dictionary.  You can pass any of the keys defined in [RAW Image Options](../raw-image-options.md).

## Return Value

A [`CIFilter`](../cifilter-swift.class.md) object.

## Discussion

The first step when working with RAW images in Core Image is to process the image using either [`init(imageData:options:)`](init(imagedata_options_)~871a42.md) or [`init(imageURL:options:)`](init(imageurl_options_)~245bf1.md). These initializers create a [`CIFilter`](../cifilter-swift.class.md) object with an [`outputImage`](outputimage.md) which is a [`CIImage`](../ciimage.md) representation of the supplied RAW image.

The newly created filter object allows you fine control over the image processing that isn’t available when working with processed images such a JPEG. The following listing shows how to create a Core Image filter based on a URL named `imageURL`. The image is processed so that its neutral temperature is set to 2,000 Kelvin (giving a blue tint) and its baseline exposure doubled. Finally, a Core Image vignette filter is applied to the processed image in the same way it would be with any other source image:

```objc
let rawFilter = CIFilter(imageURL: imageURL, options: nil)
rawFilter?.setValue(2000,    
                    forKey: kCIInputNeutralTemperatureKey)
if let baselineExposure = rawFilter?.value(forKey: kCIInputBaselineExposureKey) as? NSNumber {    
    rawFilter?.setValue(baselineExposure.doubleValue * 2.5,                        forKey: kCIInputBaselineExposureKey)
}
let vignettedImage = rawFilter?.outputImage?.applyingFilter(    
    "CIVignette",    
    withInputParameters: [kCIInputIntensityKey: 5])
if let outputImage = vignettedImage {    
    imageView.image = UIImage(ciImage: outputImage)
}
```

> **Important**
>
>  Core Image doesn’t process the supplied RAW image until the filter’s [`outputImage`](outputimage.md) is rendered. For this reason, if you supply this initializer with a RAW image of an unsupported format, the filter object will be initialized but its [`outputImage`](outputimage.md) will be `nil`.

## See Also

### Deprecated

- [`init(CVPixelBuffer:properties:options:)`](init(cvpixelbuffer_properties_options_)-7qpsv~a3b004.md) — Creates a filter from a Core Video pixel buffer. *(deprecated)*
- [`init(imageData:options:)`](init(imagedata_options_)~871a42.md) — Creates a filter that allows the processing of RAW images. *(deprecated)*
- [`CIRAWFilterOption`](../cirawfilteroption.md) *(deprecated)*
- [`serializedXMP(from:inputImageExtent:)`](serializedxmp(from_inputimageextent_)~2423fc.md) — Serializes filter parameters into XMP form that is suitable for embedding in an image. *(deprecated)*
- [`filterArray(fromSerializedXMP:inputImageExtent:error:)`](filterarray(fromserializedxmp_inputimageextent_error_)~51924a.md) — Returns an array of filter objects de-serialized from XMP data. *(deprecated)*
- [`supportedRawCameraModels()`](supportedrawcameramodels().md) *(deprecated)*
