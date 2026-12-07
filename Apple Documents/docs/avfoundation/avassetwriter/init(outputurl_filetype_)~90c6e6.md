---
title: "init(outputURL:fileType:)"
path: /documentation/avfoundation/avassetwriter/init(outputurl:filetype:)
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/init(outputurl:filetype:)
kind: init
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# init(outputURL:fileType:)

*Initializer*

Creates an object that writes media data to a container file at the output URL.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
init(outputURL: URL, fileType outputFileType: AVFileType) throws
```

## Parameters

- `outputURL`: The location of the file to write.
- `outputFileType`: The type of container file to write.

## Discussion

Writing fails if a file already exists at the output URL.

## See Also

### Creating an asset writer

- [`init(url:fileType:)`](init(url_filetype_)-xt34~736a73.md) — Returns a new object that writes media data to a container file at the output URL.
- [`init(contentType:)`](init(contenttype_)~5b43f5.md) — Creates an object that outputs segment data in a specified container format.
