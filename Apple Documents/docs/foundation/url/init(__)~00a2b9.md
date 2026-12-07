---
title: "init(_:)"
path: /documentation/foundation/url/init(_:)
url: https://developer.apple.com/documentation/foundation/url/init(_:)
kind: init
module: Foundation
platforms: "iOS 14.0+ (deprecated 16.0), iPadOS 14.0+ (deprecated 16.0), Mac Catalyst 14.0+ (deprecated 16.0), macOS 11.0+ (deprecated 13.0), tvOS 14.0+ (deprecated 16.0), watchOS 7.0+ (deprecated 9.0)"
---

# init(_:)

*Initializer*

Creates a file URL that references the local file or directory at the file path you specify.

**Availability:** iOS 14.0+ (deprecated 16.0), iPadOS 14.0+ (deprecated 16.0), Mac Catalyst 14.0+ (deprecated 16.0), macOS 11.0+ (deprecated 13.0), tvOS 14.0+ (deprecated 16.0), watchOS 7.0+ (deprecated 9.0)

```swift
init?(_ path: FilePath)
```

## Parameters

- `path`: The location in the file system.

## Discussion

This method may perform file system I/O to determine if the path is to a directory. If you know the path is to a directory, use [`init(_:isDirectory:)`](init(__isdirectory_)~0ade09.md) to avoid the file system I/O.

## See Also

### Creating a file URL from a file path

- [`init(_:isDirectory:)`](init(__isdirectory_)~0ade09.md) — Creates a file URL that references the local file or directory at the file path you specify. *(deprecated)*
- [`FilePath`](../../system/filepath.md) — Represents a location in the file system.
