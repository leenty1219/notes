---
title: "seek(toFileOffset:)"
path: /documentation/foundation/filehandle/seek(tofileoffset:)
url: https://developer.apple.com/documentation/foundation/filehandle/seek(tofileoffset:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# seek(toFileOffset:)

*Instance Method*

Moves the file pointer to the specified offset within the file represented by the receiver.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func seek(toFileOffset offset: UInt64)
```

## Parameters

- `offset`: The offset to seek to.

## Mentioned in

- [About Apple File System](../about-apple-file-system.md)

## Discussion

Raises [`fileHandleOperationException`](../nsexceptionname/filehandleoperationexception.md) if called on a file handle representing a pipe or socket, if the file descriptor is closed, or if any other error occurs.

## See Also

### Deprecated

- [`readDataToEndOfFile()`](readdatatoendoffile().md) — Reads the available data synchronously up to the end of file or maximum number of bytes. *(deprecated)*
- [`readData(ofLength:)`](readdata(oflength_)~e9dd52.md) — Reads data synchronously up to the specified number of bytes. *(deprecated)*
- [`write(_:)`](write(__)~8a0b06.md) — Writes the specified data synchronously to the file handle. *(deprecated)*
- [`offsetInFile`](offsetinfile.md) — The position of the file pointer within the file represented by the file handle. *(deprecated)*
- [`seekToEndOfFile()`](seektoendoffile().md) — Places the file pointer at the end of the file referenced by the file handle and returns the new file offset. *(deprecated)*
- [`closeFile()`](closefile().md) — Disallows further access to the represented file or communications channel and signals end of file on communications channels that permit writing. *(deprecated)*
- [`synchronizeFile()`](synchronizefile().md) — Causes all in-memory data and attributes of the file represented by the handle to write to permanent storage. *(deprecated)*
- [`truncateFile(atOffset:)`](truncatefile(atoffset_)~60467f.md) — Truncates or extends the file represented by the file handle to a specified offset within the file and puts the file pointer at that position. *(deprecated)*
- [`NSFileHandleNotificationMonitorModes`](../nsfilehandlenotificationmonitormodes.md) — Currently unused. *(deprecated)*
