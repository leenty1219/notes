---
title: "standardInput"
path: /documentation/foundation/filehandle/standardinput
url: https://developer.apple.com/documentation/foundation/filehandle/standardinput
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# standardInput

*Type Property*

The file handle associated with the standard input file.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var standardInput: FileHandle { get }
```

## Return Value

The shared file handle associated with the standard input file.

## Discussion

Conventionally this is a terminal device on which the user enters a stream of data. There’s one standard input file handle per process; it’s a shared instance.

When using this method to create a file handle object, the file handle owns its associated file descriptor and is responsible for closing it.

## See Also

### Related Documentation

- [`init(fileDescriptor:)`](init(filedescriptor_)~6ef04c.md) — Creates and returns a file handle object associated with the specified file descriptor.

### Getting a file handle

- [`standardError`](standarderror.md) — The file handle associated with the standard error file.
- [`standardOutput`](standardoutput.md) — The file handle associated with the standard output file.
- [`nullDevice`](nulldevice.md) — The file handle associated with a null device.
