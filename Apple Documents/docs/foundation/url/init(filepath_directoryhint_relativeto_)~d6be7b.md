---
title: "init(filePath:directoryHint:relativeTo:)"
path: /documentation/foundation/url/init(filepath:directoryhint:relativeto:)
url: https://developer.apple.com/documentation/foundation/url/init(filepath:directoryhint:relativeto:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(filePath:directoryHint:relativeTo:)

*Initializer*

Creates a file URL that references a path you specify as a string.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(filePath path: String, directoryHint: URL.DirectoryHint = .inferFromPath, relativeTo base: URL? = nil)
```

## Parameters

- `path`: The location in the file system, as a string.
- `directoryHint`: A hint to the initializer to indicate whether the path is a directory, or to instruct the initializer to make this determination.
- `base`: A URL that provides a file system location that the path extends.

## Mentioned in

- [Improving performance and stability when accessing the file system](../improving-performance-and-stability-when-accessing-the-file-system.md)

## See Also

### Creating a file URL from a string path

- [`URL.DirectoryHint`](directoryhint.md) — A hint to URL file APIs for handling paths that may reference directories.
- [`init(fileURLWithPath:)`](init(fileurlwithpath_)~f08a56.md) — Creates a file URL that references the local file or directory at the given path. *(deprecated)*
- [`init(fileURLWithPath:isDirectory:)`](init(fileurlwithpath_isdirectory_)~a9cd6e.md) — Creates a file URL that references the local file or directory at the given path. *(deprecated)*
- [`init(fileURLWithPath:relativeTo:)`](init(fileurlwithpath_relativeto_)~74eef8.md) — Creates a file URL that references the local file or directory at the given path, relative to a base URL. *(deprecated)*
- [`init(fileURLWithPath:isDirectory:relativeTo:)`](init(fileurlwithpath_isdirectory_relativeto_)~d46a95.md) — Creates a file URL that references the local file or directory at the given path, relative to a base URL. *(deprecated)*
- [`init(fileURLWithFileSystemRepresentation:isDirectory:relativeTo:)`](init(fileurlwithfilesystemrepresentation_isdirectory_relativeto_)~0ba9ce.md) — Creates a file URL that references the local file or directory for the file system representation of the path.
- [`init(fileReferenceLiteralResourceName:)`](init(filereferenceliteralresourcename_)~f85c9c.md) — Creates a URL from a playground file literal.
- [`init(filePath:directoryHint:)`](init(filepath_directoryhint_)~5e4850.md) — Creates a file URL that references a file path.
