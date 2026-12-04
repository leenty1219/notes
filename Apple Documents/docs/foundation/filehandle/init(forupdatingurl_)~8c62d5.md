---
title: "init(forUpdatingURL:)"
path: /documentation/foundation/filehandle/init(forupdatingurl:)
url: https://developer.apple.com/documentation/foundation/filehandle/init(forupdatingurl:)
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forUpdatingURL:)

*Initializer*

Returns a file handle initialized for reading and writing to the file, device, or named socket at the specified URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(forUpdatingURL url: URL) throws
```

## Parameters

- `url`: The URL of the file, device, or named socket to access.

## Return Value

The initialized file handle object or `nil` if no file exists at `url`.

## Discussion

The file pointer is set to the beginning of the file. The returned object responds to both `NSFileHandle``read...` messages and [`write(_:)`](write(__)~8a0b06.md).

When using this method to create a file handle object, the file handle owns its associated file descriptor and is responsible for closing it.

> **Handling Errors in Swift**
>
>  In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Related Documentation

- [`availableData`](availabledata.md) — The data currently available in the receiver.
- [`readData(ofLength:)`](readdata(oflength_)~e9dd52.md) — Reads data synchronously up to the specified number of bytes. *(deprecated)*
- [`readDataToEndOfFile()`](readdatatoendoffile().md) — Reads the available data synchronously up to the end of file or maximum number of bytes. *(deprecated)*
- [`write(_:)`](write(__)~8a0b06.md) — Writes the specified data synchronously to the file handle. *(deprecated)*

### Creating a file handle

- [`init(fileDescriptor:)`](init(filedescriptor_)~6ef04c.md) — Creates and returns a file handle object associated with the specified file descriptor.
- [`init(fileDescriptor:closeOnDealloc:)`](init(filedescriptor_closeondealloc_)~36246e.md) — Creates and returns a file handle object associated with the specified file descriptor and deallocation policy.
- [`init(forReadingAtPath:)`](init(forreadingatpath_)~7a118a.md) — Returns a file handle initialized for reading the file, device, or named socket at the specified path.
- [`init(forReadingFromURL:)`](init(forreadingfromurl_)~1d1ee7.md) — Returns a file handle initialized for reading the file, device, or named socket at the specified URL.
- [`init(forWritingAtPath:)`](init(forwritingatpath_)~c78fa1.md) — Returns a file handle initialized for writing to the file, device, or named socket at the specified path.
- [`init(forWritingToURL:)`](init(forwritingtourl_)~990a7c.md) — Returns a file handle initialized for writing to the file, device, or named socket at the specified URL.
- [`init(forUpdatingAtPath:)`](init(forupdatingatpath_)~2eae56.md) — Returns a file handle initialized for reading and writing to the file, device, or named socket at the specified path.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Returns a file handle initialized from data in an unarchiver.
