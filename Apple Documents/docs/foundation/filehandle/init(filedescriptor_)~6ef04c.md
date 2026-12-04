---
title: "init(fileDescriptor:)"
path: /documentation/foundation/filehandle/init(filedescriptor:)
url: https://developer.apple.com/documentation/foundation/filehandle/init(filedescriptor:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(fileDescriptor:)

*Initializer*

Creates and returns a file handle object associated with the specified file descriptor.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(fileDescriptor fd: Int32)
```

## Parameters

- `fd`: The POSIX file descriptor with which to initialize the file handle. This descriptor represents an open file or socket that you created previously. For example, when creating a file handle for a socket, you’d pass the value returned by the socket function.

## Return Value

A file handle initialized with `fileDescriptor`.

## Discussion

The file descriptor you pass in to this method isn’t owned by the file handle object. Therefore, you’re responsible for closing the file descriptor at some point after disposing of the file handle object.

You can create a file handle for a socket by using the result of a `socket` call as `fileDescriptor`.

## See Also

### Related Documentation

- [`closeFile()`](closefile().md) — Disallows further access to the represented file or communications channel and signals end of file on communications channels that permit writing. *(deprecated)*

### Creating a file handle

- [`init(fileDescriptor:closeOnDealloc:)`](init(filedescriptor_closeondealloc_)~36246e.md) — Creates and returns a file handle object associated with the specified file descriptor and deallocation policy.
- [`init(forReadingAtPath:)`](init(forreadingatpath_)~7a118a.md) — Returns a file handle initialized for reading the file, device, or named socket at the specified path.
- [`init(forReadingFromURL:)`](init(forreadingfromurl_)~1d1ee7.md) — Returns a file handle initialized for reading the file, device, or named socket at the specified URL.
- [`init(forWritingAtPath:)`](init(forwritingatpath_)~c78fa1.md) — Returns a file handle initialized for writing to the file, device, or named socket at the specified path.
- [`init(forWritingToURL:)`](init(forwritingtourl_)~990a7c.md) — Returns a file handle initialized for writing to the file, device, or named socket at the specified URL.
- [`init(forUpdatingAtPath:)`](init(forupdatingatpath_)~2eae56.md) — Returns a file handle initialized for reading and writing to the file, device, or named socket at the specified path.
- [`init(forUpdatingURL:)`](init(forupdatingurl_)~8c62d5.md) — Returns a file handle initialized for reading and writing to the file, device, or named socket at the specified URL.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Returns a file handle initialized from data in an unarchiver.
