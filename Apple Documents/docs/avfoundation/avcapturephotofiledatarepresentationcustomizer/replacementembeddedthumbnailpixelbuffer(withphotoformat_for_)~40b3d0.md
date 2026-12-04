---
title: "replacementEmbeddedThumbnailPixelBuffer(withPhotoFormat:for:)"
path: /documentation/avfoundation/avcapturephotofiledatarepresentationcustomizer/replacementembeddedthumbnailpixelbuffer(withphotoformat:for:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotofiledatarepresentationcustomizer/replacementembeddedthumbnailpixelbuffer(withphotoformat:for:)
kind: method
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# replacementEmbeddedThumbnailPixelBuffer(withPhotoFormat:for:)

*Instance Method*

A callback in which you can provide a replacement embedded thumbnail image with compression settings, or strip the existing embedded thumbnail image from the flattened file.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
optional func replacementEmbeddedThumbnailPixelBuffer(withPhotoFormat replacementEmbeddedThumbnailPhotoFormatOut: AutoreleasingUnsafeMutablePointer<NSDictionary?>, for photo: AVCapturePhoto) -> Unmanaged<CVPixelBuffer>?
```

## Parameters

- `replacementEmbeddedThumbnailPhotoFormatOut`: A pointer to a dictionary of keys and values from `AVFoundation/AVVideoSettings.h`.  If you pass a non-nil dictionary, [`AVVideoCodecKey`](../avvideocodeckey.md) is required, with `width` and `height` keys optional.
- `photo`: The calling instance of [`AVCapturePhoto`](../avcapturephoto.md) whose file metadata you’re modifying.

## Return Value

A pixel buffer containing a source image to be encoded to the file as the replacement thumbnail image. To preserve the existing embedded thumbnail photo to the flattened data, set `replacementEmbeddedThumbnailPhotoFormatOut` to `photo.embeddedThumbnailPhotoFormat` and return `nil`. To replace the existing embedded thumbnail, pass a replacement photo format dictionary and return a non-`nil` replacement pixel buffer.  To remove the existing embedded thumbnail, set `replacementEmbeddedThumbnailPhotoFormatOut` to `nil` and return `nil`.

## Discussion

This callback is optional. If your delegate doesn’t implement this callback, the existing metadata in the in-memory [`AVCapturePhoto`](../avcapturephoto.md) container is written directly to the file data representation.

## See Also

### Replacing or removing metadata

- [`replacementMetadata(for:)`](replacementmetadata(for_)~3ec324.md) — A callback in which you can provide replacement metadata or direct [`AVCapturePhoto`](../avcapturephoto.md) to strip existing metadata from the flattened file.
- [`replacementDepthData(for:)`](replacementdepthdata(for_)~22efba.md) — A callback in which you can provide replacement depth data or strip existing depth data from the file.
- [`replacementPortraitEffectsMatte(for:)`](replacementportraiteffectsmatte(for_)~3e7a4f.md) — A callback in which you can provide a replacement portrait effects matte, or strip the existing portrait effects matte from the file.
- [`replacementSemanticSegmentationMatte(ofType:for:)`](replacementsemanticsegmentationmatte(oftype_for_)~1ad3c3.md) — Replaces or removes the semantic segmentation matte of the specified type from the flattened file data representation.
- [`replacementAppleProRAWCompressionSettings(for:defaultSettings:maximumBitDepth:)`](replacementappleprorawcompressionsettings(for_defaultsettings_maximumbitdepth_)~56026c.md) — Replaces the compression settings the system uses when writing Apple ProRAW data to a Linear DNG file.
