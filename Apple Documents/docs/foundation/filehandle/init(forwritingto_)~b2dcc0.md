---
title: "init(forWritingTo:)"
path: /documentation/foundation/filehandle/init(forwritingto:)
url: https://developer.apple.com/documentation/foundation/filehandle/init(forwritingto:)
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forWritingTo:)

*Initializer*

Returns a file handle initialized for writing to the file, device, or named socket at the specified URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(forWritingTo url: URL) throws
```

## Parameters

- `url`: The URL of the file, device, or named socket to access.

## Return Value

The initialized file handle object or `nil` if no file exists at `url`.

## Discussion

The file pointer is set to the beginning of the file. The returned object responds only to [`write(_:)`](write(__)~8a0b06.md).

When using this method to create a file handle object, the file handle owns its associated file descriptor and is responsible for closing it.
