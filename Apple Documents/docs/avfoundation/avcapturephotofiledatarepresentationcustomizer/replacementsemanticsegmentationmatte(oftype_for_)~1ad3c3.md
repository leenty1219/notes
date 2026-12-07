---
title: "replacementSemanticSegmentationMatte(ofType:for:)"
path: /documentation/avfoundation/avcapturephotofiledatarepresentationcustomizer/replacementsemanticsegmentationmatte(oftype:for:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotofiledatarepresentationcustomizer/replacementsemanticsegmentationmatte(oftype:for:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# replacementSemanticSegmentationMatte(ofType:for:)

*Instance Method*

Replaces or removes the semantic segmentation matte of the specified type from the flattened file data representation.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
optional func replacementSemanticSegmentationMatte(ofType semanticSegmentationMatteType: AVSemanticSegmentationMatte.MatteType, for photo: AVCapturePhoto) -> AVSemanticSegmentationMatte?
```

## Parameters

- `semanticSegmentationMatteType`: The type of semantic segmentation matte to be replaced or stripped.
- `photo`: The calling instance of [`AVCapturePhoto`](../avcapturephoto.md).

## Return Value

An instance of [`AVSemanticSegmentationMatte`](../avsemanticsegmentationmatte.md). To preserve the existing matte, return `photo.```AVCapturePhoto/semanticSegmentationMatte(for:)``. To strip the existing one, return `nil`. To replace, provide a replacement [`AVSemanticSegmentationMatte`](../avsemanticsegmentationmatte.md) instance.

## Discussion

This callback is optional. If your delegate doesn’t implement this callback, the existing semantic segmentation matte of the specified type in the in-memory [`AVCapturePhoto`](../avcapturephoto.md) container is written to the file data representation.

## See Also

### Replacing or removing metadata

- [`replacementMetadata(for:)`](replacementmetadata(for_)~3ec324.md) — A callback in which you can provide replacement metadata or direct [`AVCapturePhoto`](../avcapturephoto.md) to strip existing metadata from the flattened file.
- [`replacementEmbeddedThumbnailPixelBuffer(withPhotoFormat:for:)`](replacementembeddedthumbnailpixelbuffer(withphotoformat_for_)~40b3d0.md) — A callback in which you can provide a replacement embedded thumbnail image with compression settings, or strip the existing embedded thumbnail image from the flattened file.
- [`replacementDepthData(for:)`](replacementdepthdata(for_)~22efba.md) — A callback in which you can provide replacement depth data or strip existing depth data from the file.
- [`replacementPortraitEffectsMatte(for:)`](replacementportraiteffectsmatte(for_)~3e7a4f.md) — A callback in which you can provide a replacement portrait effects matte, or strip the existing portrait effects matte from the file.
- [`replacementAppleProRAWCompressionSettings(for:defaultSettings:maximumBitDepth:)`](replacementappleprorawcompressionsettings(for_defaultsettings_maximumbitdepth_)~56026c.md) — Replaces the compression settings the system uses when writing Apple ProRAW data to a Linear DNG file.
