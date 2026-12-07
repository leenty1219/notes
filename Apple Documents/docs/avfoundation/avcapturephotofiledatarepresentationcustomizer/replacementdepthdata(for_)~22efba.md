---
title: "replacementDepthData(for:)"
path: /documentation/avfoundation/avcapturephotofiledatarepresentationcustomizer/replacementdepthdata(for:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotofiledatarepresentationcustomizer/replacementdepthdata(for:)
kind: method
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# replacementDepthData(for:)

*Instance Method*

A callback in which you can provide replacement depth data or strip existing depth data from the file.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
optional func replacementDepthData(for photo: AVCapturePhoto) -> AVDepthData?
```

## Parameters

- `photo`: The calling instance of [`AVCapturePhoto`](../avcapturephoto.md) whose file metadata you’re modifying.

## Return Value

An instance of [`AVDepthData`](../avdepthdata.md).  To preserve the existing depth data, return `photo.depthData`. To strip existing depth data, provide a replacement [`AVDepthData`](../avdepthdata.md) instance.

## Discussion

This callback is optional. If your delegate doesn’t implement this callback, the existing metadata in the in-memory [`AVCapturePhoto`](../avcapturephoto.md) container is written directly to the file data representation.

## See Also

### Replacing or removing metadata

- [`replacementMetadata(for:)`](replacementmetadata(for_)~3ec324.md) — A callback in which you can provide replacement metadata or direct [`AVCapturePhoto`](../avcapturephoto.md) to strip existing metadata from the flattened file.
- [`replacementEmbeddedThumbnailPixelBuffer(withPhotoFormat:for:)`](replacementembeddedthumbnailpixelbuffer(withphotoformat_for_)~40b3d0.md) — A callback in which you can provide a replacement embedded thumbnail image with compression settings, or strip the existing embedded thumbnail image from the flattened file.
- [`replacementPortraitEffectsMatte(for:)`](replacementportraiteffectsmatte(for_)~3e7a4f.md) — A callback in which you can provide a replacement portrait effects matte, or strip the existing portrait effects matte from the file.
- [`replacementSemanticSegmentationMatte(ofType:for:)`](replacementsemanticsegmentationmatte(oftype_for_)~1ad3c3.md) — Replaces or removes the semantic segmentation matte of the specified type from the flattened file data representation.
- [`replacementAppleProRAWCompressionSettings(for:defaultSettings:maximumBitDepth:)`](replacementappleprorawcompressionsettings(for_defaultsettings_maximumbitdepth_)~56026c.md) — Replaces the compression settings the system uses when writing Apple ProRAW data to a Linear DNG file.
