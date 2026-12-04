---
title: "readToEnd()"
path: /documentation/foundation/filehandle/readtoend()
url: https://developer.apple.com/documentation/foundation/filehandle/readtoend()
kind: method
module: Foundation
platforms: "iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15.4+, tvOS 13.4+, visionOS 1.0+, watchOS 6.2+"
---

# readToEnd()

*Instance Method*

Reads the available data synchronously up to the end of file or maximum number of bytes.

**Availability:** iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15.4+, tvOS 13.4+, visionOS 1.0+, watchOS 6.2+

```swift
func readToEnd() throws -> Data?
```

## Return Value

The data available through the file handle up to the maximum size that can be represented by an [`NSData`](../nsdata.md) object or, if a communications channel, until an end-of-file indicator is returned.

## Discussion

This method invokes [`readData(ofLength:)`](readdata(oflength_)~e9dd52.md) as part of its implementation.

## See Also

### Reading from a file handle synchronously

- [`availableData`](availabledata.md) — The data currently available in the receiver.
- [`read(upToCount:)`](read(uptocount_)~b9a8eb.md) — Reads data synchronously up to the specified number of bytes.
