---
title: "standardOutput"
path: /documentation/foundation/filehandle/standardoutput
url: https://developer.apple.com/documentation/foundation/filehandle/standardoutput
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# standardOutput

*Type Property*

The file handle associated with the standard output file.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var standardOutput: FileHandle { get }
```

## Return Value

The shared file handle associated with the standard output file.

## Discussion

Conventionally this is a terminal device that receives a stream of data from a program. There’s one standard output file handle per process; it’s a shared instance.

When using this method to create a file handle object, the file handle owns its associated file descriptor and is responsible for closing it.

## See Also

### Related Documentation

- [`init(fileDescriptor:)`](init(filedescriptor_)~6ef04c.md) — Creates and returns a file handle object associated with the specified file descriptor.

### Getting a file handle

- [`standardError`](standarderror.md) — The file handle associated with the standard error file.
- [`standardInput`](standardinput.md) — The file handle associated with the standard input file.
- [`nullDevice`](nulldevice.md) — The file handle associated with a null device.
