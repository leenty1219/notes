---
title: "init(_:isDirectory:)"
path: /documentation/foundation/url/init(_:isdirectory:)
url: https://developer.apple.com/documentation/foundation/url/init(_:isdirectory:)
kind: init
module: Foundation
platforms: "iOS 14.0+ (deprecated 16.0), iPadOS 14.0+ (deprecated 16.0), Mac Catalyst 14.0+ (deprecated 16.0), macOS 11.0+ (deprecated 13.0), tvOS 14.0+ (deprecated 16.0), watchOS 7.0+ (deprecated 9.0)"
---

# init(_:isDirectory:)

*Initializer*

Creates a file URL that references the local file or directory at the file path you specify.

**Availability:** iOS 14.0+ (deprecated 16.0), iPadOS 14.0+ (deprecated 16.0), Mac Catalyst 14.0+ (deprecated 16.0), macOS 11.0+ (deprecated 13.0), tvOS 14.0+ (deprecated 16.0), watchOS 7.0+ (deprecated 9.0)

```swift
init?(_ path: FilePath, isDirectory: Bool)
```

## Parameters

- `path`: The location in the file system.
- `isDirectory`: A Boolean value that indicates whether the location is a directory.

## Discussion

> **Note**
>
>  This method avoids file system I/O to determine if the path is to a directory. When you know that information, prefer this method to initializers without the parameter.

## See Also

### Creating a file URL from a file path

- [`init(_:)`](init(__)~00a2b9.md) — Creates a file URL that references the local file or directory at the file path you specify. *(deprecated)*
- [`FilePath`](../../system/filepath.md) — Represents a location in the file system.
