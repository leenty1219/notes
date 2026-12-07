---
title: "fileDescriptor"
path: /documentation/foundation/filehandle/filedescriptor
url: https://developer.apple.com/documentation/foundation/filehandle/filedescriptor
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileDescriptor

*Instance Property*

The POSIX file descriptor associated with the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var fileDescriptor: Int32 { get }
```

## Discussion

You can use this method to retrieve the file descriptor while it is open. If the file handle object owns the file descriptor, you must not close it yourself. However, you can use the [`closeFile()`](closefile().md) method to close the file descriptor programmatically. If you do call the [`closeFile()`](closefile().md) method, subsequent calls to this method raise an exception.

## See Also

### Related Documentation

- [`init(fileDescriptor:)`](init(filedescriptor_)~6ef04c.md) — Creates and returns a file handle object associated with the specified file descriptor.
