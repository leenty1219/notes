---
title: "init(fileURLWithPath:isDirectory:relativeTo:)"
path: /documentation/foundation/url/init(fileurlwithpath:isdirectory:relativeto:)
url: https://developer.apple.com/documentation/foundation/url/init(fileurlwithpath:isdirectory:relativeto:)
kind: init
module: Foundation
platforms: "iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 8.0+ (deprecated 27.2), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# init(fileURLWithPath:isDirectory:relativeTo:)

*Initializer*

Creates a file URL that references the local file or directory at the given path, relative to a base URL.

**Availability:** iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 8.0+ (deprecated 27.2), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
init(fileURLWithPath path: String, isDirectory: Bool, relativeTo base: URL?)
```

## Parameters

- `path`: The location in the file system.
- `isDirectory`: A Boolean value that indicates whether the location is a directory.
- `base`: A URL that provides a file system location that the path extends.

## Discussion

If the path is an empty string, the system interprets it as “.”.

> **Note**
>
>  This method avoids file system I/O to determine if the path is to a directory. When you know that information, prefer this method to initializers without the parameter.

## See Also

### Creating a file URL from a string path

- [`init(filePath:directoryHint:relativeTo:)`](init(filepath_directoryhint_relativeto_)~d6be7b.md) — Creates a file URL that references a path you specify as a string.
- [`URL.DirectoryHint`](directoryhint.md) — A hint to URL file APIs for handling paths that may reference directories.
- [`init(fileURLWithPath:)`](init(fileurlwithpath_)~f08a56.md) — Creates a file URL that references the local file or directory at the given path. *(deprecated)*
- [`init(fileURLWithPath:isDirectory:)`](init(fileurlwithpath_isdirectory_)~a9cd6e.md) — Creates a file URL that references the local file or directory at the given path. *(deprecated)*
- [`init(fileURLWithPath:relativeTo:)`](init(fileurlwithpath_relativeto_)~74eef8.md) — Creates a file URL that references the local file or directory at the given path, relative to a base URL. *(deprecated)*
- [`init(fileURLWithFileSystemRepresentation:isDirectory:relativeTo:)`](init(fileurlwithfilesystemrepresentation_isdirectory_relativeto_)~0ba9ce.md) — Creates a file URL that references the local file or directory for the file system representation of the path.
- [`init(fileReferenceLiteralResourceName:)`](init(filereferenceliteralresourcename_)~f85c9c.md) — Creates a URL from a playground file literal.
- [`init(filePath:directoryHint:)`](init(filepath_directoryhint_)~5e4850.md) — Creates a file URL that references a file path.
