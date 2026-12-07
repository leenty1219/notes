---
title: "fileURL(withFileSystemRepresentation:isDirectory:relativeTo:)"
path: /documentation/foundation/nsurl/fileurl(withfilesystemrepresentation:isdirectory:relativeto:)
url: https://developer.apple.com/documentation/foundation/nsurl/fileurl(withfilesystemrepresentation:isdirectory:relativeto:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileURL(withFileSystemRepresentation:isDirectory:relativeTo:)

*Type Method*

Returns a new URL object initialized with a C string representing a local file system path.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func fileURL(withFileSystemRepresentation path: UnsafePointer<CChar>, isDirectory isDir: Bool, relativeTo baseURL: URL?) -> URL
```

## Parameters

- `path`: A null-terminated C string in file system representation containing the path to represent as a URL. If this path is a relative path, it is treated as being relative to the current working directory.
- `isDir`: [`true`](../../swift/true.md) if the last path part is a directory, otherwise [`false`](../../swift/false.md).
- `baseURL`: The base URL for the new URL object. This must be a file URL. If `path` is absolute, this URL is ignored.

## Return Value

Returns the new object.

## Discussion

The file system representation format is described in [File System Programming Guide](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40010672).

## See Also

### Creating a URL object

- [`init(string:)`](init(string_)~61b880.md) — Initializes an NSURL object with a provided URL string.
- [`init(string:encodingInvalidCharacters:)`](init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates an instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init(string:relativeTo:)`](init(string_relativeto_)~93cfde.md) — Initializes an NSURL object with a base URL and a relative string.
- [`fileURL(withPath:isDirectory:)`](fileurl(withpath_isdirectory_)~66d88c.md) — Initializes and returns a newly created NSURL object as a file URL with a specified path.
- [`init(fileURLWithPath:isDirectory:)`](init(fileurlwithpath_isdirectory_)~a9cd6e.md) — Initializes a newly created NSURL referencing the local file or directory at `path`.
- [`fileURL(withPath:relativeTo:)`](fileurl(withpath_relativeto_)~f9a848.md) — Initializes and returns a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`init(fileURLWithPath:relativeTo:)`](init(fileurlwithpath_relativeto_)~74eef8.md) — Initializes a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`fileURL(withPath:isDirectory:relativeTo:)`](fileurl(withpath_isdirectory_relativeto_)~931e12.md) — Initializes and returns a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`init(fileURLWithPath:isDirectory:relativeTo:)`](init(fileurlwithpath_isdirectory_relativeto_)~d46a95.md) — Initializes a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`fileURL(withPath:)`](fileurl(withpath_)~e69fcf.md) — Initializes and returns a newly created NSURL object as a file URL with a specified path.
- [`init(fileURLWithPath:)`](init(fileurlwithpath_)~f08a56.md) — Initializes a newly created NSURL referencing the local file or directory at `path`.
- [`fileURL(withPathComponents:)`](fileurl(withpathcomponents_)~f48d54.md) — Initializes and returns a newly created NSURL object as a file URL with specified path components.
- [`init(resolvingAliasFileAt:options:)`](init(resolvingaliasfileat_options_)~e98dab.md) — Returns a new URL made by resolving the alias file at `url`.
- [`init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)`](init(resolvingbookmarkdata_options_relativeto_bookmarkdataisstale_)~01fde5.md) — Initializes a newly created NSURL that points to a location specified by resolving bookmark data.
- [`getFileSystemRepresentation(_:maxLength:)`](getfilesystemrepresentation(__maxlength_)~d7197a.md) — Fills the provided buffer with a C string representing a local file system path.
