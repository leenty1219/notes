---
title: "readData(ofLength:)"
path: /documentation/foundation/filehandle/readdata(oflength:)
url: https://developer.apple.com/documentation/foundation/filehandle/readdata(oflength:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# readData(ofLength:)

*Instance Method*

Reads data synchronously up to the specified number of bytes.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func readData(ofLength length: Int) -> Data
```

## Parameters

- `length`: The number of bytes to read from the file handle.

## Return Value

The data available through the receiver up to a maximum of `length` bytes, or the maximum size that can be represented by an [`NSData`](../nsdata.md) object, whichever is the smaller.

## Discussion

If the handle represents a file, this method returns the data obtained by reading `length` bytes starting at the current file pointer. If `length` bytes aren’t available, this method returns the data from the current file pointer to the end of the file. If the handle represents a communications channel, the method reads up to `length` bytes from the channel. Returns an empty `NSData` object if the handle is at the file’s end or if the communications channel returns an end-of-file indicator.

> **Important**
>
>  This method raises [`fileHandleOperationException`](../nsexceptionname/filehandleoperationexception.md) if attempts to determine the file-handle type fail or if attempts to read from the file or channel fail.

## See Also

### Related Documentation

- [`availableData`](availabledata.md) — The data currently available in the receiver.

### Deprecated

- [`readDataToEndOfFile()`](readdatatoendoffile().md) — Reads the available data synchronously up to the end of file or maximum number of bytes. *(deprecated)*
- [`write(_:)`](write(__)~8a0b06.md) — Writes the specified data synchronously to the file handle. *(deprecated)*
- [`offsetInFile`](offsetinfile.md) — The position of the file pointer within the file represented by the file handle. *(deprecated)*
- [`seekToEndOfFile()`](seektoendoffile().md) — Places the file pointer at the end of the file referenced by the file handle and returns the new file offset. *(deprecated)*
- [`seek(toFileOffset:)`](seek(tofileoffset_)~fab8e9.md) — Moves the file pointer to the specified offset within the file represented by the receiver. *(deprecated)*
- [`closeFile()`](closefile().md) — Disallows further access to the represented file or communications channel and signals end of file on communications channels that permit writing. *(deprecated)*
- [`synchronizeFile()`](synchronizefile().md) — Causes all in-memory data and attributes of the file represented by the handle to write to permanent storage. *(deprecated)*
- [`truncateFile(atOffset:)`](truncatefile(atoffset_)~60467f.md) — Truncates or extends the file represented by the file handle to a specified offset within the file and puts the file pointer at that position. *(deprecated)*
- [`NSFileHandleNotificationMonitorModes`](../nsfilehandlenotificationmonitormodes.md) — Currently unused. *(deprecated)*
