---
title: "init(forReadingAtPath:)"
path: /documentation/foundation/filehandle/init(forreadingatpath:)
url: https://developer.apple.com/documentation/foundation/filehandle/init(forreadingatpath:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forReadingAtPath:)

*Initializer*

Returns a file handle initialized for reading the file, device, or named socket at the specified path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init?(forReadingAtPath path: String)
```

## Parameters

- `path`: The path to the file, device, or named socket to access.

## Return Value

The initialized file handle object or `nil` if no file exists at `path`.

## Discussion

The system sets the file pointer to the beginning of the file. You can’t write data to the returned file handle object. Use the [`readDataToEndOfFile()`](readdatatoendoffile().md) or [`readData(ofLength:)`](readdata(oflength_)~e9dd52.md) methods to read data from it.

When using this method to create a file handle object, the file handle owns its associated file descriptor and is responsible for closing it.

## See Also

### Related Documentation

- [`availableData`](availabledata.md) — The data currently available in the receiver.
- [`readData(ofLength:)`](readdata(oflength_)~e9dd52.md) — Reads data synchronously up to the specified number of bytes. *(deprecated)*
- [`readDataToEndOfFile()`](readdatatoendoffile().md) — Reads the available data synchronously up to the end of file or maximum number of bytes. *(deprecated)*

### Creating a file handle

- [`init(fileDescriptor:)`](init(filedescriptor_)~6ef04c.md) — Creates and returns a file handle object associated with the specified file descriptor.
- [`init(fileDescriptor:closeOnDealloc:)`](init(filedescriptor_closeondealloc_)~36246e.md) — Creates and returns a file handle object associated with the specified file descriptor and deallocation policy.
- [`init(forReadingFromURL:)`](init(forreadingfromurl_)~1d1ee7.md) — Returns a file handle initialized for reading the file, device, or named socket at the specified URL.
- [`init(forWritingAtPath:)`](init(forwritingatpath_)~c78fa1.md) — Returns a file handle initialized for writing to the file, device, or named socket at the specified path.
- [`init(forWritingToURL:)`](init(forwritingtourl_)~990a7c.md) — Returns a file handle initialized for writing to the file, device, or named socket at the specified URL.
- [`init(forUpdatingAtPath:)`](init(forupdatingatpath_)~2eae56.md) — Returns a file handle initialized for reading and writing to the file, device, or named socket at the specified path.
- [`init(forUpdatingURL:)`](init(forupdatingurl_)~8c62d5.md) — Returns a file handle initialized for reading and writing to the file, device, or named socket at the specified URL.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Returns a file handle initialized from data in an unarchiver.
