---
title: "RAW Image Options"
path: /documentation/coreimage/raw-image-options
url: https://developer.apple.com/documentation/coreimage/raw-image-options
kind: collectionGroup
module: Core Image
---

# RAW Image Options

*API Collection*

Options for creating a [`CIFilter`](cifilter-swift.class.md) object from RAW image data.

## Overview

You can also use the key [`kCIInputEVKey`](kciinputevkey.md) for RAW images.

## Topics

### Constants

- [`decoderVersion`](cirawfilteroption/decoderversion.md) — A key for the version number of the method to be used for decoding. A newly initialized object defaults to the newest available decoder version for the given image type. You can request an alternative, older version to maintain compatibi... *(deprecated)*
- [`supportedDecoderVersions`](cirawfilteroption/supporteddecoderversions.md) — A key for the supported decoder versions. *(deprecated)*
- [`boostAmount`](cirawfilteroption/boostamount.md) — A key for the amount of boost to apply to an image. *(deprecated)*
- [`neutralChromaticityX`](cirawfilteroption/neutralchromaticityx.md) — The x value of the chromaticity. *(deprecated)*
- [`neutralChromaticityY`](cirawfilteroption/neutralchromaticityy.md) — The y value of the chromaticity. *(deprecated)*
- [`neutralTemperature`](cirawfilteroption/neutraltemperature.md) — A key for neutral temperature. *(deprecated)*
- [`neutralTint`](cirawfilteroption/neutraltint.md) — A key for the neutral tint. *(deprecated)*
- [`neutralLocation`](cirawfilteroption/neutrallocation.md) — A key for the neutral position. Use this key to set the location in geometric coordinates of the unrotated output image that should be used as neutral. You cannot query this value; it is undefined for reading. The associated value is a t... *(deprecated)*
- [`scaleFactor`](cirawfilteroption/scalefactor.md) — A key for the scale factor. *(deprecated)*
- [`allowDraftMode`](cirawfilteroption/allowdraftmode.md) — A key for allowing draft mode. *(deprecated)*
- [`ignoreImageOrientation`](cirawfilteroption/ignoreimageorientation.md) — A key for specifying whether to ignore the image orientation *(deprecated)*
- [`imageOrientation`](cirawfilteroption/imageorientation.md) — A key for the image orientation. *(deprecated)*
- [`enableSharpening`](cirawfilteroption/enablesharpening.md) — A key for the sharpening state. *(deprecated)*
- [`enableChromaticNoiseTracking`](cirawfilteroption/enablechromaticnoisetracking.md) — A key for progressive chromatic noise tracking (based on ISO and exposure time). *(deprecated)*
- [`noiseReductionAmount`](cirawfilteroption/noisereductionamount.md) — A key for the amount to reduce noise in the image. *(deprecated)*
- [`enableVendorLensCorrection`](cirawfilteroption/enablevendorlenscorrection.md) — A key for whether to automatically correct for image distortion from known lenses. *(deprecated)*
- [`luminanceNoiseReductionAmount`](cirawfilteroption/luminancenoisereductionamount.md) — A key for the amount of noise reduction to apply to luminance data in the image. *(deprecated)*
- [`colorNoiseReductionAmount`](cirawfilteroption/colornoisereductionamount.md) — A key for the amount of noise reduction to apply to color data in the image. *(deprecated)*
- [`noiseReductionSharpnessAmount`](cirawfilteroption/noisereductionsharpnessamount.md) — A key for the amount of sharpness enhancement to apply during noise reduction. *(deprecated)*
- [`noiseReductionContrastAmount`](cirawfilteroption/noisereductioncontrastamount.md) — A key for the amount of contrast enhancement to apply during noise reduction. *(deprecated)*
- [`noiseReductionDetailAmount`](cirawfilteroption/noisereductiondetailamount.md) — A key for the amount of detail enhancement to apply during noise reduction. *(deprecated)*
- [`boostShadowAmount`](cirawfilteroption/boostshadowamount.md) — A key for the amount to boost the shadow areas of the image. *(deprecated)*
- [`kCIInputBiasKey`](kciinputbiaskey.md) — Simple bias value.
- [`linearSpaceFilter`](cirawfilteroption/linearspacefilter.md) — A key for the filter to apply to the image while it is temporarily in a linear color space as part of  RAW image processing. The associated value must be a [`CIFilter`](cifilter-swift.class.md) object. *(deprecated)*
- [`outputNativeSize`](cirawfilteroption/outputnativesize.md) — A key for the full native size of the original, non-transformed RAW image. The associated value is a [`CIVector`](civector.md) object whose X and Y values are the image’s width and height. This key is read-only. *(deprecated)*
- [`activeKeys`](cirawfilteroption/activekeys.md) — A key for the set of input keys available for use. *(deprecated)*

## See Also

### Constants

- [Filter Attribute Keys](filter-attribute-keys.md) — Attributes for a filter and its parameters.
- [Data Type Attributes](data-type-attributes.md) — Numeric data types.
- [Vector Quantity Attributes](vector-quantity-attributes.md) — Vector data types.
- [Color Attribute Keys](color-attribute-keys.md) — Color types.
- [Image Attribute Keys](image-attribute-keys.md) — Image Types
- [Filter Category Keys](filter-category-keys.md) — Categories of filters.
- [Options for Applying a Filter](options-for-applying-a-filter.md) — Options that control the application of a custom Core Image filter.
- [User Interface Control Options](user-interface-control-options.md) — Sets of controls for various user scenarios.
- [User Interface Options](user-interface-options.md) — Keys or values for the size of the input parameter controls for a filter view.
- [Filter Parameter Keys](filter-parameter-keys.md) — Keys for input parameters to filters.
