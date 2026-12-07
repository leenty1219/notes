---
title: "availablePhotoFileTypes"
path: /documentation/avfoundation/avcapturephotooutput/availablephotofiletypes
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/availablephotofiletypes
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# availablePhotoFileTypes

*Instance Property*

The list of file types currently supported for photo capture and output.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
var availablePhotoFileTypes: [AVFileType] { get }
```

## Discussion

When you issue a photo capture request, you can separately specify the format for capturing or encoding image data and the container format for producing output files containing that data. However, each file type supports only a specific set of image data types.

After choosing an output file type, use the [`supportedPhotoCodecTypes(for:)`](supportedphotocodectypes(for_)~22d506.md) (for capture in compressed formats such as HEVC and JPEG) or [`supportedPhotoPixelFormatTypesForFileType:`](supportedphotopixelformattypesforfiletype_~3d1471.md) (for capture in uncompressed formats such as TIFF) method to choose an appropriate data format before creating a photo settings object.

## See Also

### Determining supported file types

- [`availableRawPhotoFileTypes`](availablerawphotofiletypes.md) — The list of file types currently supported for RAW format capture and output.
