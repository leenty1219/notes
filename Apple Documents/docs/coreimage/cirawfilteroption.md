---
title: "CIRAWFilterOption"
path: /documentation/coreimage/cirawfilteroption
url: https://developer.apple.com/documentation/coreimage/cirawfilteroption
kind: struct
module: Core Image
platforms: "iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.5+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)"
---

# CIRAWFilterOption

*Structure*

**Availability:** iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.5+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2)

```swift
struct CIRAWFilterOption
```

## Topics

### Initializers

- [`init(rawValue:)`](cirawfilteroption/init(rawvalue_)~856649.md) *(deprecated)*

### Type Properties

- [`activeKeys`](cirawfilteroption/activekeys.md) — A key for the set of input keys available for use. *(deprecated)*
- [`allowDraftMode`](cirawfilteroption/allowdraftmode.md) — A key for allowing draft mode. *(deprecated)*
- [`baselineExposure`](cirawfilteroption/baselineexposure.md) — The amount of baseline exposure applied. *(deprecated)*
- [`boostAmount`](cirawfilteroption/boostamount.md) — A key for the amount of boost to apply to an image. *(deprecated)*
- [`boostShadowAmount`](cirawfilteroption/boostshadowamount.md) — A key for the amount to boost the shadow areas of the image. *(deprecated)*
- [`ciInputEnableEDRModeKey`](cirawfilteroption/ciinputenableedrmodekey.md) *(deprecated)*
- [`ciInputLocalToneMapAmountKey`](cirawfilteroption/ciinputlocaltonemapamountkey.md) *(deprecated)*
- [`colorNoiseReductionAmount`](cirawfilteroption/colornoisereductionamount.md) — A key for the amount of noise reduction to apply to color data in the image. *(deprecated)*
- [`decoderVersion`](cirawfilteroption/decoderversion.md) — A key for the version number of the method to be used for decoding. A newly initialized object defaults to the newest available decoder version for the given image type. You can request an alternative, older version to maintain compatibi... *(deprecated)*
- [`disableGamutMap`](cirawfilteroption/disablegamutmap.md) — Whether or not to disable gamut mapping. *(deprecated)*
- [`enableChromaticNoiseTracking`](cirawfilteroption/enablechromaticnoisetracking.md) — A key for progressive chromatic noise tracking (based on ISO and exposure time). *(deprecated)*
- [`enableSharpening`](cirawfilteroption/enablesharpening.md) — A key for the sharpening state. *(deprecated)*
- [`enableVendorLensCorrection`](cirawfilteroption/enablevendorlenscorrection.md) — A key for whether to automatically correct for image distortion from known lenses. *(deprecated)*
- [`ignoreImageOrientation`](cirawfilteroption/ignoreimageorientation.md) — A key for specifying whether to ignore the image orientation *(deprecated)*
- [`imageOrientation`](cirawfilteroption/imageorientation.md) — A key for the image orientation. *(deprecated)*
- [`linearSpaceFilter`](cirawfilteroption/linearspacefilter.md) — A key for the filter to apply to the image while it is temporarily in a linear color space as part of  RAW image processing. The associated value must be a [`CIFilter`](cifilter-swift.class.md) object. *(deprecated)*
- [`luminanceNoiseReductionAmount`](cirawfilteroption/luminancenoisereductionamount.md) — A key for the amount of noise reduction to apply to luminance data in the image. *(deprecated)*
- [`moireAmount`](cirawfilteroption/moireamount.md) — The amount of moiré reduction to apply. *(deprecated)*
- [`neutralChromaticityX`](cirawfilteroption/neutralchromaticityx.md) — The x value of the chromaticity. *(deprecated)*
- [`neutralChromaticityY`](cirawfilteroption/neutralchromaticityy.md) — The y value of the chromaticity. *(deprecated)*
- [`neutralLocation`](cirawfilteroption/neutrallocation.md) — A key for the neutral position. Use this key to set the location in geometric coordinates of the unrotated output image that should be used as neutral. You cannot query this value; it is undefined for reading. The associated value is a t... *(deprecated)*
- [`neutralTemperature`](cirawfilteroption/neutraltemperature.md) — A key for neutral temperature. *(deprecated)*
- [`neutralTint`](cirawfilteroption/neutraltint.md) — A key for the neutral tint. *(deprecated)*
- [`noiseReductionAmount`](cirawfilteroption/noisereductionamount.md) — A key for the amount to reduce noise in the image. *(deprecated)*
- [`noiseReductionContrastAmount`](cirawfilteroption/noisereductioncontrastamount.md) — A key for the amount of contrast enhancement to apply during noise reduction. *(deprecated)*
- [`noiseReductionDetailAmount`](cirawfilteroption/noisereductiondetailamount.md) — A key for the amount of detail enhancement to apply during noise reduction. *(deprecated)*
- [`noiseReductionSharpnessAmount`](cirawfilteroption/noisereductionsharpnessamount.md) — A key for the amount of sharpness enhancement to apply during noise reduction. *(deprecated)*
- [`outputNativeSize`](cirawfilteroption/outputnativesize.md) — A key for the full native size of the original, non-transformed RAW image. The associated value is a [`CIVector`](civector.md) object whose X and Y values are the image’s width and height. This key is read-only. *(deprecated)*
- [`propertiesKey`](cirawfilteroption/propertieskey.md) *(deprecated)*
- [`scaleFactor`](cirawfilteroption/scalefactor.md) — A key for the scale factor. *(deprecated)*
- [`supportedDecoderVersions`](cirawfilteroption/supporteddecoderversions.md) — A key for the supported decoder versions. *(deprecated)*

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Deprecated

- [`init(CVPixelBuffer:properties:options:)`](cifilter-swift.class/init(cvpixelbuffer_properties_options_)-7qpsv~a3b004.md) — Creates a filter from a Core Video pixel buffer. *(deprecated)*
- [`init(imageData:options:)`](cifilter-swift.class/init(imagedata_options_)~871a42.md) — Creates a filter that allows the processing of RAW images. *(deprecated)*
- [`init(imageURL:options:)`](cifilter-swift.class/init(imageurl_options_)~245bf1.md) — Creates a filter that allows the processing of RAW images. *(deprecated)*
- [`serializedXMP(from:inputImageExtent:)`](cifilter-swift.class/serializedxmp(from_inputimageextent_)~2423fc.md) — Serializes filter parameters into XMP form that is suitable for embedding in an image. *(deprecated)*
- [`filterArray(fromSerializedXMP:inputImageExtent:error:)`](cifilter-swift.class/filterarray(fromserializedxmp_inputimageextent_error_)~51924a.md) — Returns an array of filter objects de-serialized from XMP data. *(deprecated)*
- [`supportedRawCameraModels()`](cifilter-swift.class/supportedrawcameramodels().md) *(deprecated)*
