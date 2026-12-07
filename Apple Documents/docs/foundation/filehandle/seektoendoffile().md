---
title: "seekToEndOfFile()"
path: /documentation/foundation/filehandle/seektoendoffile()
url: https://developer.apple.com/documentation/foundation/filehandle/seektoendoffile()
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# seekToEndOfFile()

*Instance Method*

Places the file pointer at the end of the file referenced by the file handle and returns the new file offset.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func seekToEndOfFile() -> UInt64
```

## Return Value

The file offset with the file pointer at the end of the file. This is therefore equal to the size of the file.

## Discussion

Raises [`fileHandleOperationException`](../nsexceptionname/filehandleoperationexception.md) if called on a file handle representing a pipe or socket, if the file descriptor is closed, or if any other error occurs while seeking.

## See Also

### Deprecated

- [`readDataToEndOfFile()`](readdatatoendoffile().md) — Reads the available data synchronously up to the end of file or maximum number of bytes. *(deprecated)*
- [`readData(ofLength:)`](readdata(oflength_)~e9dd52.md) — Reads data synchronously up to the specified number of bytes. *(deprecated)*
- [`write(_:)`](write(__)~8a0b06.md) — Writes the specified data synchronously to the file handle. *(deprecated)*
- [`offsetInFile`](offsetinfile.md) — The position of the file pointer within the file represented by the file handle. *(deprecated)*
- [`seek(toFileOffset:)`](seek(tofileoffset_)~fab8e9.md) — Moves the file pointer to the specified offset within the file represented by the receiver. *(deprecated)*
- [`closeFile()`](closefile().md) — Disallows further access to the represented file or communications channel and signals end of file on communications channels that permit writing. *(deprecated)*
- [`synchronizeFile()`](synchronizefile().md) — Causes all in-memory data and attributes of the file represented by the handle to write to permanent storage. *(deprecated)*
- [`truncateFile(atOffset:)`](truncatefile(atoffset_)~60467f.md) — Truncates or extends the file represented by the file handle to a specified offset within the file and puts the file pointer at that position. *(deprecated)*
- [`NSFileHandleNotificationMonitorModes`](../nsfilehandlenotificationmonitormodes.md) — Currently unused. *(deprecated)*
