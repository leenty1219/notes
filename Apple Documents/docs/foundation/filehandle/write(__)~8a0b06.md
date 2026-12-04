---
title: "write(_:)"
path: /documentation/foundation/filehandle/write(_:)
url: https://developer.apple.com/documentation/foundation/filehandle/write(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# write(_:)

*Instance Method*

Writes the specified data synchronously to the file handle.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func write(_ data: Data)
```

## Parameters

- `data`: The data to write to the file handle.

## Discussion

If the handle represents a file, writing takes place at the file pointer’s current position. After it writes the data, the method advances the file pointer by the number of bytes written.

> **Important**
>
>  This method raises [`fileHandleOperationException`](../nsexceptionname/filehandleoperationexception.md) if the file descriptor is closed or isn’t valid, if the handle represents an unconnected pipe or socket endpoint, if there isn’t any free space on the file system, or if any other writing error occurs.

## See Also

### Related Documentation

- [`availableData`](availabledata.md) — The data currently available in the receiver.

### Deprecated

- [`readDataToEndOfFile()`](readdatatoendoffile().md) — Reads the available data synchronously up to the end of file or maximum number of bytes. *(deprecated)*
- [`readData(ofLength:)`](readdata(oflength_)~e9dd52.md) — Reads data synchronously up to the specified number of bytes. *(deprecated)*
- [`offsetInFile`](offsetinfile.md) — The position of the file pointer within the file represented by the file handle. *(deprecated)*
- [`seekToEndOfFile()`](seektoendoffile().md) — Places the file pointer at the end of the file referenced by the file handle and returns the new file offset. *(deprecated)*
- [`seek(toFileOffset:)`](seek(tofileoffset_)~fab8e9.md) — Moves the file pointer to the specified offset within the file represented by the receiver. *(deprecated)*
- [`closeFile()`](closefile().md) — Disallows further access to the represented file or communications channel and signals end of file on communications channels that permit writing. *(deprecated)*
- [`synchronizeFile()`](synchronizefile().md) — Causes all in-memory data and attributes of the file represented by the handle to write to permanent storage. *(deprecated)*
- [`truncateFile(atOffset:)`](truncatefile(atoffset_)~60467f.md) — Truncates or extends the file represented by the file handle to a specified offset within the file and puts the file pointer at that position. *(deprecated)*
- [`NSFileHandleNotificationMonitorModes`](../nsfilehandlenotificationmonitormodes.md) — Currently unused. *(deprecated)*
