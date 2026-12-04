---
title: "availableVideoCodecTypesForAssetWriter(writingTo:)"
path: /documentation/avfoundation/avcapturevideodataoutput/availablevideocodectypesforassetwriter(writingto:)
url: https://developer.apple.com/documentation/avfoundation/avcapturevideodataoutput/availablevideocodectypesforassetwriter(writingto:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# availableVideoCodecTypesForAssetWriter(writingTo:)

*Instance Method*

The video codecs that the output supports for writing video to the output file.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
func availableVideoCodecTypesForAssetWriter(writingTo outputFileType: AVFileType) -> [AVVideoCodecType]
```

## Parameters

- `outputFileType`: The UTI of the output file type.

## Return Value

An array of video codecs.

## See Also

### Retrieving supported video types

- [`availableVideoPixelFormatTypes`](availablevideopixelformattypes.md) — The video pixel formats the output supports.
- [`availableVideoCodecTypes`](availablevideocodectypes.md) — The video codecs that the output supports.
- [`AVVideoCodecType`](../avvideocodectype.md) — A set of constants that describe the codecs the system supports for video capture.
