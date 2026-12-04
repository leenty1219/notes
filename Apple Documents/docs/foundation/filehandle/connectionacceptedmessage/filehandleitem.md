---
title: "fileHandleItem"
path: /documentation/foundation/filehandle/connectionacceptedmessage/filehandleitem
url: https://developer.apple.com/documentation/foundation/filehandle/connectionacceptedmessage/filehandleitem
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# fileHandleItem

*Instance Property*

A result instance that contains either the file handle representing the “near” end of a socket connection, or an error.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var fileHandleItem: Result<FileHandle, POSIXError>
```
