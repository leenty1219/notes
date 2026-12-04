---
title: "init(fileDescriptor:closeOnDealloc:)"
path: /documentation/foundation/filehandle/init(filedescriptor:closeondealloc:)
url: https://developer.apple.com/documentation/foundation/filehandle/init(filedescriptor:closeondealloc:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(fileDescriptor:closeOnDealloc:)

*Initializer*

Creates and returns a file handle object associated with the specified file descriptor and deallocation policy.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(fileDescriptor fd: Int32, closeOnDealloc closeopt: Bool)
```

## Parameters

- `fd`: The POSIX file descriptor with which to initialize the file handle.
- `closeopt`: [`true`](../../swift/true.md) if the returned file handle object should take ownership of the file descriptor and close it for you or [`false`](../../swift/false.md) if you want to maintain ownership of the file descriptor.

## Return Value

An initialized file handle object.

## Discussion

If `flag` is [`false`](../../swift/false.md), the file descriptor you pass in to this method isn’t owned by the file handle object. In such a case, you’re responsible for closing the file descriptor at some point after disposing of the file handle object. If you want the file handle object to close the descriptor for you automatically, pass [`true`](../../swift/true.md) for the `flag` parameter.

## See Also

### Related Documentation

- [`closeFile()`](closefile().md) — Disallows further access to the represented file or communications channel and signals end of file on communications channels that permit writing. *(deprecated)*

### Creating a file handle

- [`init(fileDescriptor:)`](init(filedescriptor_)~6ef04c.md) — Creates and returns a file handle object associated with the specified file descriptor.
- [`init(forReadingAtPath:)`](init(forreadingatpath_)~7a118a.md) — Returns a file handle initialized for reading the file, device, or named socket at the specified path.
- [`init(forReadingFromURL:)`](init(forreadingfromurl_)~1d1ee7.md) — Returns a file handle initialized for reading the file, device, or named socket at the specified URL.
- [`init(forWritingAtPath:)`](init(forwritingatpath_)~c78fa1.md) — Returns a file handle initialized for writing to the file, device, or named socket at the specified path.
- [`init(forWritingToURL:)`](init(forwritingtourl_)~990a7c.md) — Returns a file handle initialized for writing to the file, device, or named socket at the specified URL.
- [`init(forUpdatingAtPath:)`](init(forupdatingatpath_)~2eae56.md) — Returns a file handle initialized for reading and writing to the file, device, or named socket at the specified path.
- [`init(forUpdatingURL:)`](init(forupdatingurl_)~8c62d5.md) — Returns a file handle initialized for reading and writing to the file, device, or named socket at the specified URL.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Returns a file handle initialized from data in an unarchiver.
