---
title: "init(coder:)"
path: /documentation/foundation/filehandle/init(coder:)
url: https://developer.apple.com/documentation/foundation/filehandle/init(coder:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(coder:)

*Initializer*

Returns a file handle initialized from data in an unarchiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(coder: NSCoder)
```

## See Also

### Creating a file handle

- [`init(fileDescriptor:)`](init(filedescriptor_)~6ef04c.md) — Creates and returns a file handle object associated with the specified file descriptor.
- [`init(fileDescriptor:closeOnDealloc:)`](init(filedescriptor_closeondealloc_)~36246e.md) — Creates and returns a file handle object associated with the specified file descriptor and deallocation policy.
- [`init(forReadingAtPath:)`](init(forreadingatpath_)~7a118a.md) — Returns a file handle initialized for reading the file, device, or named socket at the specified path.
- [`init(forReadingFromURL:)`](init(forreadingfromurl_)~1d1ee7.md) — Returns a file handle initialized for reading the file, device, or named socket at the specified URL.
- [`init(forWritingAtPath:)`](init(forwritingatpath_)~c78fa1.md) — Returns a file handle initialized for writing to the file, device, or named socket at the specified path.
- [`init(forWritingToURL:)`](init(forwritingtourl_)~990a7c.md) — Returns a file handle initialized for writing to the file, device, or named socket at the specified URL.
- [`init(forUpdatingAtPath:)`](init(forupdatingatpath_)~2eae56.md) — Returns a file handle initialized for reading and writing to the file, device, or named socket at the specified path.
- [`init(forUpdatingURL:)`](init(forupdatingurl_)~8c62d5.md) — Returns a file handle initialized for reading and writing to the file, device, or named socket at the specified URL.
