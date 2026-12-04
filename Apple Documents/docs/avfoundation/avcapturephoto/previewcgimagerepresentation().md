---
title: "previewCGImageRepresentation()"
path: /documentation/avfoundation/avcapturephoto/previewcgimagerepresentation()
url: https://developer.apple.com/documentation/avfoundation/avcapturephoto/previewcgimagerepresentation()
kind: method
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# previewCGImageRepresentation()

*Instance Method*

Extracts and returns the captured photo’s preview image as a Core Graphics image object.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
func previewCGImageRepresentation() -> CGImage?
```

## Return Value

A Core Graphics image representation of the captured photo, or `nil` if either the image cannot be converted or a preview image was not requested as part of the photo capture.

## See Also

### Packaging data for file output

- [`fileDataRepresentation(with:)`](filedatarepresentation(with_)~751555.md) — Gets a customized representation of the photo data.
- [`AVCapturePhotoFileDataRepresentationCustomizer`](../avcapturephotofiledatarepresentationcustomizer.md) — A protocol that defines the methods to implement to customize the packaging of photo data.
- [`fileDataRepresentation()`](filedatarepresentation().md) — Generates and returns a flat data representation of the photo and its attachments.
- [`cgImageRepresentation()`](cgimagerepresentation().md) — Extracts and returns the captured photo’s primary image as a Core Graphics image object.
- [`fileDataRepresentation(withReplacementMetadata:replacementEmbeddedThumbnailPhotoFormat:replacementEmbeddedThumbnailPixelBuffer:replacementDepthData:)`](filedatarepresentation(withreplacementmetadata_replacementembeddedthumbnailphotoformat_replacementembeddedthumbnailpixel~3079fe.md) — Generates and returns a flat data representation of the photo using the specified replacements for some or all of its attachments. *(deprecated)*
