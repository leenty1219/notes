---
title: "AVCapturePhotoFileDataRepresentationCustomizer"
path: /documentation/avfoundation/avcapturephotofiledatarepresentationcustomizer
url: https://developer.apple.com/documentation/avfoundation/avcapturephotofiledatarepresentationcustomizer
kind: protocol
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCapturePhotoFileDataRepresentationCustomizer

*Protocol*

A protocol that defines the methods to implement to customize the packaging of photo data.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
protocol AVCapturePhotoFileDataRepresentationCustomizer : NSObjectProtocol
```

## Mentioned in

- [Capturing photos in RAW and Apple ProRAW formats](capturing-photos-in-raw-and-apple-proraw-formats.md)

## Overview

AVCapturePhoto is a wrapper representing a photo in a file container. To flatten the photo to an [`NSData`](../foundation/nsdata.md) object to write to file, call [`fileDataRepresentation()`](avcapturephoto/filedatarepresentation().md). For more complex flattening operations such as replacing or stripping metadata, call [`fileDataRepresentation(with:)`](avcapturephoto/filedatarepresentation(with_)~751555.md) and provide a delegate for customized replacement or stripping behavior. This delegate’s methods are called synchronously before the flattening process begins.

## Topics

### Replacing or removing metadata

- [`replacementMetadata(for:)`](avcapturephotofiledatarepresentationcustomizer/replacementmetadata(for_)~3ec324.md) — A callback in which you can provide replacement metadata or direct [`AVCapturePhoto`](avcapturephoto.md) to strip existing metadata from the flattened file.
- [`replacementEmbeddedThumbnailPixelBuffer(withPhotoFormat:for:)`](avcapturephotofiledatarepresentationcustomizer/replacementembeddedthumbnailpixelbuffer(withphotoformat_for_)~40b3d0.md) — A callback in which you can provide a replacement embedded thumbnail image with compression settings, or strip the existing embedded thumbnail image from the flattened file.
- [`replacementDepthData(for:)`](avcapturephotofiledatarepresentationcustomizer/replacementdepthdata(for_)~22efba.md) — A callback in which you can provide replacement depth data or strip existing depth data from the file.
- [`replacementPortraitEffectsMatte(for:)`](avcapturephotofiledatarepresentationcustomizer/replacementportraiteffectsmatte(for_)~3e7a4f.md) — A callback in which you can provide a replacement portrait effects matte, or strip the existing portrait effects matte from the file.
- [`replacementSemanticSegmentationMatte(ofType:for:)`](avcapturephotofiledatarepresentationcustomizer/replacementsemanticsegmentationmatte(oftype_for_)~1ad3c3.md) — Replaces or removes the semantic segmentation matte of the specified type from the flattened file data representation.
- [`replacementAppleProRAWCompressionSettings(for:defaultSettings:maximumBitDepth:)`](avcapturephotofiledatarepresentationcustomizer/replacementappleprorawcompressionsettings(for_defaultsettings_maximumbitdepth_)~56026c.md) — Replaces the compression settings the system uses when writing Apple ProRAW data to a Linear DNG file.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Packaging data for file output

- [`fileDataRepresentation(with:)`](avcapturephoto/filedatarepresentation(with_)~751555.md) — Gets a customized representation of the photo data.
- [`fileDataRepresentation()`](avcapturephoto/filedatarepresentation().md) — Generates and returns a flat data representation of the photo and its attachments.
- [`cgImageRepresentation()`](avcapturephoto/cgimagerepresentation().md) — Extracts and returns the captured photo’s primary image as a Core Graphics image object.
- [`previewCGImageRepresentation()`](avcapturephoto/previewcgimagerepresentation().md) — Extracts and returns the captured photo’s preview image as a Core Graphics image object.
- [`fileDataRepresentation(withReplacementMetadata:replacementEmbeddedThumbnailPhotoFormat:replacementEmbeddedThumbnailPixelBuffer:replacementDepthData:)`](avcapturephoto/filedatarepresentation(withreplacementmetadata_replacementembeddedthumbnailphotoformat_replacementembeddedthumbnailpixel~3079fe.md) — Generates and returns a flat data representation of the photo using the specified replacements for some or all of its attachments. *(deprecated)*
