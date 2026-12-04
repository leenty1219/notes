---
title: "init(fileURLWithFileSystemRepresentation:isDirectory:relativeTo:)"
path: /documentation/foundation/url/init(fileurlwithfilesystemrepresentation:isdirectory:relativeto:)
url: https://developer.apple.com/documentation/foundation/url/init(fileurlwithfilesystemrepresentation:isdirectory:relativeto:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(fileURLWithFileSystemRepresentation:isDirectory:relativeTo:)

*Initializer*

Creates a file URL that references the local file or directory for the file system representation of the path.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(fileURLWithFileSystemRepresentation path: UnsafePointer<Int8>, isDirectory: Bool, relativeTo base: URL?)
```

## Parameters

- `path`: The location in the file system.
- `isDirectory`: A Boolean value that indicates whether the location is a directory.

## Discussion

File system representation is a null-terminated C string with canonical UTF-8 encoding.

## See Also

### Creating a file URL from a string path

- [`init(filePath:directoryHint:relativeTo:)`](init(filepath_directoryhint_relativeto_)~d6be7b.md) — Creates a file URL that references a path you specify as a string.
- [`URL.DirectoryHint`](directoryhint.md) — A hint to URL file APIs for handling paths that may reference directories.
- [`init(fileURLWithPath:)`](init(fileurlwithpath_)~f08a56.md) — Creates a file URL that references the local file or directory at the given path. *(deprecated)*
- [`init(fileURLWithPath:isDirectory:)`](init(fileurlwithpath_isdirectory_)~a9cd6e.md) — Creates a file URL that references the local file or directory at the given path. *(deprecated)*
- [`init(fileURLWithPath:relativeTo:)`](init(fileurlwithpath_relativeto_)~74eef8.md) — Creates a file URL that references the local file or directory at the given path, relative to a base URL. *(deprecated)*
- [`init(fileURLWithPath:isDirectory:relativeTo:)`](init(fileurlwithpath_isdirectory_relativeto_)~d46a95.md) — Creates a file URL that references the local file or directory at the given path, relative to a base URL. *(deprecated)*
- [`init(fileReferenceLiteralResourceName:)`](init(filereferenceliteralresourcename_)~f85c9c.md) — Creates a URL from a playground file literal.
- [`init(filePath:directoryHint:)`](init(filepath_directoryhint_)~5e4850.md) — Creates a file URL that references a file path.
