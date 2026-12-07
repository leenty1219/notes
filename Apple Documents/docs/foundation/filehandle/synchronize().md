---
title: "synchronize()"
path: /documentation/foundation/filehandle/synchronize()
url: https://developer.apple.com/documentation/foundation/filehandle/synchronize()
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# synchronize()

*Instance Method*

Causes all in-memory data and attributes of the file represented by the file handle to write to permanent storage.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func synchronize() throws
```

## Discussion

Programs that require the file to always be in a known state should call this method. An invocation of this method doesn’t return until memory is flushed.

## See Also

### Operating on a file

- [`close()`](close().md) — Disallows further access to the represented file or communications channel and signals end of file on communications channels that permit writing.
- [`truncate(atOffset:)`](truncate(atoffset_)~25cc8a.md) — Truncates or extends the file represented by the file handle to a specified offset within the file and puts the file pointer at that position.
