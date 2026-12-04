---
title: "close()"
path: /documentation/foundation/filehandle/close()
url: https://developer.apple.com/documentation/foundation/filehandle/close()
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# close()

*Instance Method*

Disallows further access to the represented file or communications channel and signals end of file on communications channels that permit writing.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func close() throws
```

## Discussion

If the file handle object owns its file descriptor, it automatically closes that descriptor when deallocated. If you initialized the file handle object using the [`init(fileDescriptor:)`](init(filedescriptor_)~6ef04c.md) method, or you initialized it using the [`init(fileDescriptor:closeOnDealloc:)`](init(filedescriptor_closeondealloc_)~36246e.md) and passed [`false`](../../swift/false.md) for the `flag` parameter, you can use this method to close the file descriptor; otherwise, you must close the file descriptor yourself.

After calling this method, you may still use the file handle object, but you must not attempt to read or write data or use the object to operate on the file descriptor. Attempts to read or write a closed file descriptor raise an exception.

## See Also

### Operating on a file

- [`synchronize()`](synchronize().md) — Causes all in-memory data and attributes of the file represented by the file handle to write to permanent storage.
- [`truncate(atOffset:)`](truncate(atoffset_)~25cc8a.md) — Truncates or extends the file represented by the file handle to a specified offset within the file and puts the file pointer at that position.
