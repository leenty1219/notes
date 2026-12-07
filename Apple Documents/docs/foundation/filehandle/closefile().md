---
title: "closeFile()"
path: /documentation/foundation/filehandle/closefile()
url: https://developer.apple.com/documentation/foundation/filehandle/closefile()
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# closeFile()

*Instance Method*

Disallows further access to the represented file or communications channel and signals end of file on communications channels that permit writing.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func closeFile()
```

## Discussion

If the file handle object owns its file descriptor, it automatically closes that descriptor when it is deallocated. If you initialized the file handle object using the [`init(fileDescriptor:)`](init(filedescriptor_)~6ef04c.md) method, or you initialized it using the [`init(fileDescriptor:closeOnDealloc:)`](init(filedescriptor_closeondealloc_)~36246e.md) and passed [`false`](../../swift/false.md) for the `flag` parameter, you can use this method to close the file descriptor; otherwise, you must close the file descriptor yourself.

After calling this method, you may still use the file handle object but must not attempt to read or write data or use the object to operate on the file descriptor. Attempts to read or write a closed file descriptor raise an exception.

## See Also

### Deprecated

- [`readDataToEndOfFile()`](readdatatoendoffile().md) — Reads the available data synchronously up to the end of file or maximum number of bytes. *(deprecated)*
- [`readData(ofLength:)`](readdata(oflength_)~e9dd52.md) — Reads data synchronously up to the specified number of bytes. *(deprecated)*
- [`write(_:)`](write(__)~8a0b06.md) — Writes the specified data synchronously to the file handle. *(deprecated)*
- [`offsetInFile`](offsetinfile.md) — The position of the file pointer within the file represented by the file handle. *(deprecated)*
- [`seekToEndOfFile()`](seektoendoffile().md) — Places the file pointer at the end of the file referenced by the file handle and returns the new file offset. *(deprecated)*
- [`seek(toFileOffset:)`](seek(tofileoffset_)~fab8e9.md) — Moves the file pointer to the specified offset within the file represented by the receiver. *(deprecated)*
- [`synchronizeFile()`](synchronizefile().md) — Causes all in-memory data and attributes of the file represented by the handle to write to permanent storage. *(deprecated)*
- [`truncateFile(atOffset:)`](truncatefile(atoffset_)~60467f.md) — Truncates or extends the file represented by the file handle to a specified offset within the file and puts the file pointer at that position. *(deprecated)*
- [`NSFileHandleNotificationMonitorModes`](../nsfilehandlenotificationmonitormodes.md) — Currently unused. *(deprecated)*
