---
title: "seek(toOffset:)"
path: /documentation/foundation/filehandle/seek(tooffset:)
url: https://developer.apple.com/documentation/foundation/filehandle/seek(tooffset:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# seek(toOffset:)

*Instance Method*

Moves the file pointer to the specified offset within the file.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func seek(toOffset offset: UInt64) throws
```

## Parameters

- `offset`: The offset to seek to.

## Discussion

> **Throws**
>
> Throws an error if called on a file handle representing a pipe or socket, if the file descriptor is closed, or if any other error occurs while seeking.

## See Also

### Seeking within a file

- [`offset()`](offset().md) — Gets the position of the file pointer within the file.
- [`seekToEnd()`](seektoend().md) — Places the file pointer at the end of the file referenced by the file handle and returns the new file offset.
