---
title: "filePathURL"
path: /documentation/foundation/nsurl/filepathurl
url: https://developer.apple.com/documentation/foundation/nsurl/filepathurl
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# filePathURL

*Instance Property*

A file path URL that points to the same resource as the URL object. (read-only)

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var filePathURL: URL? { get }
```

## Discussion

If the receiver is a file reference URL, this property contains a copy of the URL converted to a file path URL. If the receiver’s URL is a file path URL, this property contains the original URL. If the original URL is not a file URL, or if the resource is not reachable or no longer exists, this property contains `nil`.

## See Also

### Modifying and Converting a File URL

- [`fileReferenceURL()`](filereferenceurl().md) — Returns a new file reference URL that points to the same resource as the receiver.
- [`appendingPathComponent(_:)`](appendingpathcomponent(__)~5c3c5e.md) — Returns a new URL by appending a path component to the original URL.
- [`appendingPathComponent(_:isDirectory:)`](appendingpathcomponent(__isdirectory_)~931b3e.md) — Returns a new URL by appending a path component to the original URL, along with a trailing slash if the component is a directory.
- [`appendingPathComponent(_:conformingTo:)`](appendingpathcomponent(__conformingto_)~2a0848.md) — Returns a URL by appending the specified path component with the file extension for a uniform type identifier.
- [`appendingPathExtension(_:)`](appendingpathextension(__)~b0cea5.md) — Returns a new URL by appending a path extension to the original URL.
- [`appendingPathExtension(for:)`](appendingpathextension(for_)~a441a7.md) — Returns a URL by appending the path extension for a uniform type identifier.
- [`deletingLastPathComponent`](deletinglastpathcomponent.md) — A URL you create by removing the last path component from the receiver. (read-only)
- [`deletingPathExtension`](deletingpathextension.md) — A URL you create by removing the path extension from the receiver, if any. (read-only)
- [`resolvingSymlinksInPath`](resolvingsymlinksinpath.md) — A URL that points to the same resource as the receiver and includes no symbolic links. (read-only)
- [`standardizingPath`](standardizingpath.md) — A URL that points to the same resource as the original URL using an absolute path. (read-only)
- [`hasDirectoryPath`](hasdirectorypath.md) — A Boolean value that indicates whether the URL string’s path represents a directory.
