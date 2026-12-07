---
title: "standardizingPath"
path: /documentation/foundation/nsurl/standardizingpath
url: https://developer.apple.com/documentation/foundation/nsurl/standardizingpath
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# standardizingPath

*Instance Property*

A URL that points to the same resource as the original URL using an absolute path. (read-only)

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var standardizingPath: URL? { get }
```

## Discussion

This property only works on URLs with the `file:` path scheme. For all other URLs, it returns a copy of the original URL.

Like [`standardizingPath`](../nsstring/standardizingpath.md), this property can make the following changes in the provided URL:

- Expand an initial tilde expression using [`expandingTildeInPath`](../nsstring/expandingtildeinpath.md).
- Reduce empty components and references to the current directory (that is, the sequences “//” and “/./”) to single path separators.
- In absolute paths only, resolve references to the parent directory (that is, the component “..”) to the real parent directory if possible using [`resolvingSymlinksInPath`](../nsstring/resolvingsymlinksinpath.md), which consults the file system to resolve each potential symbolic link.

In relative paths, because symbolic links can’t be resolved, references to the parent directory are left in place.

- Remove an initial component of “/private” from the path if the result still indicates an existing file or directory (checked by consulting the file system).

Note that the path contained by this property may still have symbolic link components in it. Note also that this property only works with file paths (not, for example, string representations of URLs).

## See Also

### Modifying and Converting a File URL

- [`filePathURL`](filepathurl.md) — A file path URL that points to the same resource as the URL object. (read-only)
- [`fileReferenceURL()`](filereferenceurl().md) — Returns a new file reference URL that points to the same resource as the receiver.
- [`appendingPathComponent(_:)`](appendingpathcomponent(__)~5c3c5e.md) — Returns a new URL by appending a path component to the original URL.
- [`appendingPathComponent(_:isDirectory:)`](appendingpathcomponent(__isdirectory_)~931b3e.md) — Returns a new URL by appending a path component to the original URL, along with a trailing slash if the component is a directory.
- [`appendingPathComponent(_:conformingTo:)`](appendingpathcomponent(__conformingto_)~2a0848.md) — Returns a URL by appending the specified path component with the file extension for a uniform type identifier.
- [`appendingPathExtension(_:)`](appendingpathextension(__)~b0cea5.md) — Returns a new URL by appending a path extension to the original URL.
- [`appendingPathExtension(for:)`](appendingpathextension(for_)~a441a7.md) — Returns a URL by appending the path extension for a uniform type identifier.
- [`deletingLastPathComponent`](deletinglastpathcomponent.md) — A URL you create by removing the last path component from the receiver. (read-only)
- [`deletingPathExtension`](deletingpathextension.md) — A URL you create by removing the path extension from the receiver, if any. (read-only)
- [`resolvingSymlinksInPath`](resolvingsymlinksinpath.md) — A URL that points to the same resource as the receiver and includes no symbolic links. (read-only)
- [`hasDirectoryPath`](hasdirectorypath.md) — A Boolean value that indicates whether the URL string’s path represents a directory.
