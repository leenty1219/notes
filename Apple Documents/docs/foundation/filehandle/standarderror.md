---
title: "standardError"
path: /documentation/foundation/filehandle/standarderror
url: https://developer.apple.com/documentation/foundation/filehandle/standarderror
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# standardError

*Type Property*

The file handle associated with the standard error file.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var standardError: FileHandle { get }
```

## Return Value

The shared file handle associated with the standard error file.

## Discussion

Conventionally this is a terminal device where the system sends error messages. There’s one standard error file handle per process; it’s a shared instance.

When using this method to create a file handle object, the file handle owns its associated file descriptor and is responsible for closing it.

## See Also

### Related Documentation

- [`init(fileDescriptor:)`](init(filedescriptor_)~6ef04c.md) — Creates and returns a file handle object associated with the specified file descriptor.

### Getting a file handle

- [`standardInput`](standardinput.md) — The file handle associated with the standard input file.
- [`standardOutput`](standardoutput.md) — The file handle associated with the standard output file.
- [`nullDevice`](nulldevice.md) — The file handle associated with a null device.
