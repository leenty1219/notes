---
title: "init(url:fileType:)"
path: /documentation/avfoundation/avassetwriter/init(url:filetype:)-xt34
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/init(url:filetype:)-xt34
kind: init
module: AVFoundation
platforms: "iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# init(url:fileType:)

*Initializer*

Returns a new object that writes media data to a container file at the output URL.

**Availability:** iOS 4.1+, iPadOS 4.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
convenience init(url outputURL: URL, fileType outputFileType: AVFileType) throws
```

## Parameters

- `outputURL`: The location of the file to write.
- `outputFileType`: The type of container file to write.

## Return Value

A new asset writer.

## Discussion

Writing fails if a file already exists at the output URL.

## See Also

### Creating an asset writer

- [`init(outputURL:fileType:)`](init(outputurl_filetype_)~90c6e6.md) — Creates an object that writes media data to a container file at the output URL.
- [`init(contentType:)`](init(contenttype_)~5b43f5.md) — Creates an object that outputs segment data in a specified container format.
