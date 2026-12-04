---
title: "appendingPathExtension(for:)"
path: /documentation/foundation/nsurl/appendingpathextension(for:)
url: https://developer.apple.com/documentation/foundation/nsurl/appendingpathextension(for:)
kind: method
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# appendingPathExtension(for:)

*Instance Method*

Returns a URL by appending the path extension for a uniform type identifier.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
func appendingPathExtension(for contentType: UTType) -> URL
```

## Parameters

- `contentType`: The uniform type identifer to use for the extension.

## Return Value

A new URL with the type’s preferred extension appended.

## Discussion

For more information about types, see [`Uniform Type Identifiers`](../../uniformtypeidentifiers.md).

## See Also

### Modifying and Converting a File URL

- [`filePathURL`](filepathurl.md) — A file path URL that points to the same resource as the URL object. (read-only)
- [`fileReferenceURL()`](filereferenceurl().md) — Returns a new file reference URL that points to the same resource as the receiver.
- [`appendingPathComponent(_:)`](appendingpathcomponent(__)~5c3c5e.md) — Returns a new URL by appending a path component to the original URL.
- [`appendingPathComponent(_:isDirectory:)`](appendingpathcomponent(__isdirectory_)~931b3e.md) — Returns a new URL by appending a path component to the original URL, along with a trailing slash if the component is a directory.
- [`appendingPathComponent(_:conformingTo:)`](appendingpathcomponent(__conformingto_)~2a0848.md) — Returns a URL by appending the specified path component with the file extension for a uniform type identifier.
- [`appendingPathExtension(_:)`](appendingpathextension(__)~b0cea5.md) — Returns a new URL by appending a path extension to the original URL.
- [`deletingLastPathComponent`](deletinglastpathcomponent.md) — A URL you create by removing the last path component from the receiver. (read-only)
- [`deletingPathExtension`](deletingpathextension.md) — A URL you create by removing the path extension from the receiver, if any. (read-only)
- [`resolvingSymlinksInPath`](resolvingsymlinksinpath.md) — A URL that points to the same resource as the receiver and includes no symbolic links. (read-only)
- [`standardizingPath`](standardizingpath.md) — A URL that points to the same resource as the original URL using an absolute path. (read-only)
- [`hasDirectoryPath`](hasdirectorypath.md) — A Boolean value that indicates whether the URL string’s path represents a directory.
