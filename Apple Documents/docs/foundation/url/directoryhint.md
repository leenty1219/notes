---
title: "URL.DirectoryHint"
path: /documentation/foundation/url/directoryhint
url: https://developer.apple.com/documentation/foundation/url/directoryhint
kind: enum
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# URL.DirectoryHint

*Enumeration*

A hint to URL file APIs for handling paths that may reference directories.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum DirectoryHint
```

## Topics

### Hints

- [`URL.DirectoryHint.isDirectory`](directoryhint/isdirectory.md) — A hint that specifies that a given path is a directory.
- [`URL.DirectoryHint.notDirectory`](directoryhint/notdirectory.md) — A hint that specifies that a given path isn’t a directory.
- [`URL.DirectoryHint.checkFileSystem`](directoryhint/checkfilesystem.md) — A hint that directs a URL call to consult the file system to determine whether the path references a directory.
- [`URL.DirectoryHint.inferFromPath`](directoryhint/inferfrompath.md) — A hint that directs a URL call to infer whether a path references a directory based on whether it has a trailing slash.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a file URL from a string path

- [`init(filePath:directoryHint:relativeTo:)`](init(filepath_directoryhint_relativeto_)~d6be7b.md) — Creates a file URL that references a path you specify as a string.
- [`init(fileURLWithPath:)`](init(fileurlwithpath_)~f08a56.md) — Creates a file URL that references the local file or directory at the given path. *(deprecated)*
- [`init(fileURLWithPath:isDirectory:)`](init(fileurlwithpath_isdirectory_)~a9cd6e.md) — Creates a file URL that references the local file or directory at the given path. *(deprecated)*
- [`init(fileURLWithPath:relativeTo:)`](init(fileurlwithpath_relativeto_)~74eef8.md) — Creates a file URL that references the local file or directory at the given path, relative to a base URL. *(deprecated)*
- [`init(fileURLWithPath:isDirectory:relativeTo:)`](init(fileurlwithpath_isdirectory_relativeto_)~d46a95.md) — Creates a file URL that references the local file or directory at the given path, relative to a base URL. *(deprecated)*
- [`init(fileURLWithFileSystemRepresentation:isDirectory:relativeTo:)`](init(fileurlwithfilesystemrepresentation_isdirectory_relativeto_)~0ba9ce.md) — Creates a file URL that references the local file or directory for the file system representation of the path.
- [`init(fileReferenceLiteralResourceName:)`](init(filereferenceliteralresourcename_)~f85c9c.md) — Creates a URL from a playground file literal.
- [`init(filePath:directoryHint:)`](init(filepath_directoryhint_)~5e4850.md) — Creates a file URL that references a file path.
