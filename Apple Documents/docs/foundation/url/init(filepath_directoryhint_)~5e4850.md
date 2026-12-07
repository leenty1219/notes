---
title: "init(filePath:directoryHint:)"
path: /documentation/foundation/url/init(filepath:directoryhint:)
url: https://developer.apple.com/documentation/foundation/url/init(filepath:directoryhint:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(filePath:directoryHint:)

*Initializer*

Creates a file URL that references a file path.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init?(filePath path: FilePath, directoryHint: URL.DirectoryHint = .inferFromPath)
```

## Parameters

- `path`: The location in the file system.
- `directoryHint`: A hint to the initializer to indicate whether the path is a directory, or to instruct the initializer to make this determination.

## See Also

### Creating a file URL from a string path

- [`init(filePath:directoryHint:relativeTo:)`](init(filepath_directoryhint_relativeto_)~d6be7b.md) — Creates a file URL that references a path you specify as a string.
- [`URL.DirectoryHint`](directoryhint.md) — A hint to URL file APIs for handling paths that may reference directories.
- [`init(fileURLWithPath:)`](init(fileurlwithpath_)~f08a56.md) — Creates a file URL that references the local file or directory at the given path. *(deprecated)*
- [`init(fileURLWithPath:isDirectory:)`](init(fileurlwithpath_isdirectory_)~a9cd6e.md) — Creates a file URL that references the local file or directory at the given path. *(deprecated)*
- [`init(fileURLWithPath:relativeTo:)`](init(fileurlwithpath_relativeto_)~74eef8.md) — Creates a file URL that references the local file or directory at the given path, relative to a base URL. *(deprecated)*
- [`init(fileURLWithPath:isDirectory:relativeTo:)`](init(fileurlwithpath_isdirectory_relativeto_)~d46a95.md) — Creates a file URL that references the local file or directory at the given path, relative to a base URL. *(deprecated)*
- [`init(fileURLWithFileSystemRepresentation:isDirectory:relativeTo:)`](init(fileurlwithfilesystemrepresentation_isdirectory_relativeto_)~0ba9ce.md) — Creates a file URL that references the local file or directory for the file system representation of the path.
- [`init(fileReferenceLiteralResourceName:)`](init(filereferenceliteralresourcename_)~f85c9c.md) — Creates a URL from a playground file literal.
