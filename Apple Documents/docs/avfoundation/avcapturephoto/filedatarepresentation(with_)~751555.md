---
title: "fileDataRepresentation(with:)"
path: /documentation/avfoundation/avcapturephoto/filedatarepresentation(with:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephoto/filedatarepresentation(with:)
kind: method
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# fileDataRepresentation(with:)

*Instance Method*

Gets a customized representation of the photo data.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
func fileDataRepresentation(with customizer: any AVCapturePhotoFileDataRepresentationCustomizer) -> Data?
```

## Parameters

- `customizer`: An object that customizes the returned metadata, image thumbnail, or depth data.

## Return Value

A data representation of the photo.

## Mentioned in

- [Capturing photos in RAW and Apple ProRAW formats](../capturing-photos-in-raw-and-apple-proraw-formats.md)
- [Configuring camera capture to collect a Portrait Effects matte](../configuring-camera-capture-to-collect-a-portrait-effects-matte.md)

## See Also

### Packaging data for file output

- [`AVCapturePhotoFileDataRepresentationCustomizer`](../avcapturephotofiledatarepresentationcustomizer.md) — A protocol that defines the methods to implement to customize the packaging of photo data.
- [`fileDataRepresentation()`](filedatarepresentation().md) — Generates and returns a flat data representation of the photo and its attachments.
- [`cgImageRepresentation()`](cgimagerepresentation().md) — Extracts and returns the captured photo’s primary image as a Core Graphics image object.
- [`previewCGImageRepresentation()`](previewcgimagerepresentation().md) — Extracts and returns the captured photo’s preview image as a Core Graphics image object.
- [`fileDataRepresentation(withReplacementMetadata:replacementEmbeddedThumbnailPhotoFormat:replacementEmbeddedThumbnailPixelBuffer:replacementDepthData:)`](filedatarepresentation(withreplacementmetadata_replacementembeddedthumbnailphotoformat_replacementembeddedthumbnailpixel~3079fe.md) — Generates and returns a flat data representation of the photo using the specified replacements for some or all of its attachments. *(deprecated)*
