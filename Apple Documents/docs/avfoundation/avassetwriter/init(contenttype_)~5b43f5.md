---
title: "init(contentType:)"
path: /documentation/avfoundation/avassetwriter/init(contenttype:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/init(contenttype:)
kind: init
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# init(contentType:)

*Initializer*

Creates an object that outputs segment data in a specified container format.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
init(contentType outputContentType: UTType)
```

## Parameters

- `outputContentType`: A type that indicates the format of the segment data to output.

## Discussion

Use this initializer to create an asset writer that outputs segment data to an adopter of the [`AVAssetWriterDelegate`](../avassetwriterdelegate.md) protocol. For example, you can create an asset writer object to write an MPEG-4 file as shown below:

```swift
// Create a UTType for the MP4 file type.
guard let contentType = UTType(AVFileType.mp4.rawValue) else { return }
let assetWriter = AVAssetWriter(contentType: contentType)
```

## See Also

### Creating an asset writer

- [`init(url:fileType:)`](init(url_filetype_)-xt34~736a73.md) — Returns a new object that writes media data to a container file at the output URL.
- [`init(outputURL:fileType:)`](init(outputurl_filetype_)~90c6e6.md) — Creates an object that writes media data to a container file at the output URL.
