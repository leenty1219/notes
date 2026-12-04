---
title: "availableImageDataCodecTypes"
path: /documentation/avfoundation/avcapturestillimageoutput/availableimagedatacodectypes
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/availableimagedatacodectypes
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.15)"
---

# availableImageDataCodecTypes

*Instance Property*

The supported image codec formats that can be specified as output settings.

**Availability:** iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.15)

```swift
var availableImageDataCodecTypes: [AVVideoCodecType] { get }
```

## Discussion

The value of this property is an array of `NSString` objects that you can use as values for the [`AVVideoCodecKey`](../avvideocodeckey.md) in the [`outputSettings`](outputsettings.md) property.

## See Also

### Configuring image settings

- [`isHighResolutionStillImageOutputEnabled`](ishighresolutionstillimageoutputenabled.md) — A Boolean value that indicates whether the receiver should emit still images at the highest resolution supported by its source `AVCaptureDevice` objects `activeFormat` property. *(deprecated)*
- [`availableImageDataCVPixelFormatTypes`](availableimagedatacvpixelformattypes.md) — The supported image pixel formats that can be specified as output settings. *(deprecated)*
- [`outputSettings`](outputsettings.md) — The compression settings for the output. *(deprecated)*
- [Video settings](../video-settings.md) — Configure video processing settings using standard key and value constants.
