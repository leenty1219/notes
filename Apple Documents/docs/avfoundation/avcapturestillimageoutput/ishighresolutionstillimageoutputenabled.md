---
title: "isHighResolutionStillImageOutputEnabled"
path: /documentation/avfoundation/avcapturestillimageoutput/ishighresolutionstillimageoutputenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/ishighresolutionstillimageoutputenabled
kind: property
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 14.0+ (deprecated 13.1), macOS 10.14+ (deprecated 10.15)"
---

# isHighResolutionStillImageOutputEnabled

*Instance Property*

A Boolean value that indicates whether the receiver should emit still images at the highest resolution supported by its source `AVCaptureDevice` objects `activeFormat` property.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 14.0+ (deprecated 13.1), macOS 10.14+ (deprecated 10.15)

```swift
var isHighResolutionStillImageOutputEnabled: Bool { get set }
```

## Discussion

By default, `AVCaptureStillImageOutput` emits images with the same dimensions as its source [`AVCaptureDevice`](../avcapturedevice.md) instance’s `activeFormat.formatDescription`.  However, if you set this property to [`true`](../../swift/true.md), the receiver emits still images at the capture device’s [`highResolutionStillImageDimensions`](../avcapturedevice/format/highresolutionstillimagedimensions.md) value.

> **Note**
>
>  If you enable video stabilization by setting `preferredVideoStabilizationMode` to [`true`](../../swift/true.md) for any output, the high resolution still images emitted by `AVCaptureStillImageOutput` may be smaller by 10% or more.

## See Also

### Configuring image settings

- [`availableImageDataCVPixelFormatTypes`](availableimagedatacvpixelformattypes.md) — The supported image pixel formats that can be specified as output settings. *(deprecated)*
- [`availableImageDataCodecTypes`](availableimagedatacodectypes.md) — The supported image codec formats that can be specified as output settings. *(deprecated)*
- [`outputSettings`](outputsettings.md) — The compression settings for the output. *(deprecated)*
- [Video settings](../video-settings.md) — Configure video processing settings using standard key and value constants.
