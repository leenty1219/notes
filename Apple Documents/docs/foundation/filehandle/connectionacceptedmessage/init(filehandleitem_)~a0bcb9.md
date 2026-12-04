---
title: "init(fileHandleItem:)"
path: /documentation/foundation/filehandle/connectionacceptedmessage/init(filehandleitem:)
url: https://developer.apple.com/documentation/foundation/filehandle/connectionacceptedmessage/init(filehandleitem:)
kind: init
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(fileHandleItem:)

*Initializer*

Creates a message for a file handle connection acceptance.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init(fileHandleItem: Result<FileHandle, POSIXError>)
```

## Parameters

- `fileHandleItem`: A result instance containing either the file handle representing the “near” end of a socket connection, or an error.
