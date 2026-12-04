---
title: "fileURL(withPath:relativeTo:)"
path: /documentation/foundation/nsurl/fileurl(withpath:relativeto:)
url: https://developer.apple.com/documentation/foundation/nsurl/fileurl(withpath:relativeto:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileURL(withPath:relativeTo:)

*Type Method*

Initializes and returns a newly created file NSURL referencing the local file or directory at path, relative to a base URL.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func fileURL(withPath path: String, relativeTo baseURL: URL?) -> URL
```

## Mentioned in

- [Improving performance and stability when accessing the file system](../improving-performance-and-stability-when-accessing-the-file-system.md)

## Discussion

Better to use `fileURLWithPath:isDirectory:relativeToURL:` if you know if the path is a directory vs non-directory, as it saves an I/O.

## See Also

### Creating a URL object

- [`init(string:)`](init(string_)~61b880.md) — Initializes an NSURL object with a provided URL string.
- [`init(string:encodingInvalidCharacters:)`](init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates an instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init(string:relativeTo:)`](init(string_relativeto_)~93cfde.md) — Initializes an NSURL object with a base URL and a relative string.
- [`fileURL(withPath:isDirectory:)`](fileurl(withpath_isdirectory_)~66d88c.md) — Initializes and returns a newly created NSURL object as a file URL with a specified path.
- [`init(fileURLWithPath:isDirectory:)`](init(fileurlwithpath_isdirectory_)~a9cd6e.md) — Initializes a newly created NSURL referencing the local file or directory at `path`.
- [`init(fileURLWithPath:relativeTo:)`](init(fileurlwithpath_relativeto_)~74eef8.md) — Initializes a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`fileURL(withPath:isDirectory:relativeTo:)`](fileurl(withpath_isdirectory_relativeto_)~931e12.md) — Initializes and returns a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`init(fileURLWithPath:isDirectory:relativeTo:)`](init(fileurlwithpath_isdirectory_relativeto_)~d46a95.md) — Initializes a newly created file NSURL referencing the local file or directory at path, relative to a base URL.
- [`fileURL(withPath:)`](fileurl(withpath_)~e69fcf.md) — Initializes and returns a newly created NSURL object as a file URL with a specified path.
- [`init(fileURLWithPath:)`](init(fileurlwithpath_)~f08a56.md) — Initializes a newly created NSURL referencing the local file or directory at `path`.
- [`fileURL(withPathComponents:)`](fileurl(withpathcomponents_)~f48d54.md) — Initializes and returns a newly created NSURL object as a file URL with specified path components.
- [`init(resolvingAliasFileAt:options:)`](init(resolvingaliasfileat_options_)~e98dab.md) — Returns a new URL made by resolving the alias file at `url`.
- [`init(resolvingBookmarkData:options:relativeTo:bookmarkDataIsStale:)`](init(resolvingbookmarkdata_options_relativeto_bookmarkdataisstale_)~01fde5.md) — Initializes a newly created NSURL that points to a location specified by resolving bookmark data.
- [`fileURL(withFileSystemRepresentation:isDirectory:relativeTo:)`](fileurl(withfilesystemrepresentation_isdirectory_relativeto_)~5d9d1b.md) — Returns a new URL object initialized with a C string representing a local file system path.
- [`getFileSystemRepresentation(_:maxLength:)`](getfilesystemrepresentation(__maxlength_)~d7197a.md) — Fills the provided buffer with a C string representing a local file system path.
