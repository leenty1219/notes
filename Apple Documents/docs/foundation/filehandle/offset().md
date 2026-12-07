---
title: "offset()"
path: /documentation/foundation/filehandle/offset()
url: https://developer.apple.com/documentation/foundation/filehandle/offset()
kind: method
module: Foundation
platforms: "iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15.4+, tvOS 13.4+, visionOS 1.0+, watchOS 6.2+"
---

# offset()

*Instance Method*

Gets the position of the file pointer within the file.

**Availability:** iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15.4+, tvOS 13.4+, visionOS 1.0+, watchOS 6.2+

```swift
func offset() throws -> UInt64
```

## Return Value

The position of the file pointer within the file.

## Discussion

Throws an error if called on a file handle representing a pipe or socket, or if the file descriptor is closed.

## See Also

### Seeking within a file

- [`seekToEnd()`](seektoend().md) — Places the file pointer at the end of the file referenced by the file handle and returns the new file offset.
- [`seek(toOffset:)`](seek(tooffset_)~b2d1ec.md) — Moves the file pointer to the specified offset within the file.
