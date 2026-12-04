---
title: "fileHandleForReading"
path: /documentation/foundation/pipe/filehandleforreading
url: https://developer.apple.com/documentation/foundation/pipe/filehandleforreading
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileHandleForReading

*Instance Property*

The receiver’s read file handle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var fileHandleForReading: FileHandle { get }
```

## Discussion

The descriptor represented by this object is deleted, and the object itself is automatically deallocated when the receiver is deallocated.

You use the returned file handle to read from the pipe using `NSFileHandle`’s read methods—[`availableData`](../filehandle/availabledata.md), [`readDataToEndOfFile()`](../filehandle/readdatatoendoffile().md), and [`readData(ofLength:)`](../filehandle/readdata(oflength_)~e9dd52.md).

You don’t need to send [`closeFile()`](../filehandle/closefile().md) to this object or explicitly release the object after you have finished using it.

## See Also

### Getting the File Handles for a Pipe

- [`fileHandleForWriting`](filehandleforwriting.md) — The receiver’s write file handle.
