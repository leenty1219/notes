---
title: "appending(path:directoryHint:)"
path: /documentation/foundation/url/appending(path:directoryhint:)
url: https://developer.apple.com/documentation/foundation/url/appending(path:directoryhint:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# appending(path:directoryHint:)

*Instance Method*

Returns a URL by appending the specified path to the URL, with a hint for handling directory awareness.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func appending<S>(path: S, directoryHint: URL.DirectoryHint = .inferFromPath) -> URL where S : StringProtocol
```

## Parameters

- `path`: The path to add.
- `directoryHint`: A hint to the method to indicate whether the path is a directory, or to instruct the method to make this determination. Defaults to [`URL.DirectoryHint.inferFromPath`](directoryhint/inferfrompath.md).

## Return Value

A new URL that appends the specified path to the original URL.

## Mentioned in

- [Improving performance and stability when accessing the file system](../improving-performance-and-stability-when-accessing-the-file-system.md)

## Discussion

This method doesn’t percent-encode any path separators (`/`) in the path component before appending the component to the path. If you want this encoding, use [`appending(component:directoryHint:)`](appending(component_directoryhint_)~d643b1.md) instead.

## See Also

### Adding path components

- [`append(path:directoryHint:)`](append(path_directoryhint_)~dfa8cc.md) — Appends a path to the URL, with a hint for handling directory awareness.
- [`append(component:directoryHint:)`](append(component_directoryhint_)~8258b6.md) — Appends a path component to the URL, with a hint for handling directory awareness.
- [`appendPathComponent(_:)`](appendpathcomponent(__)~cc7a72.md) — Appends a path component to the URL. *(deprecated)*
- [`appendPathComponent(_:isDirectory:)`](appendpathcomponent(__isdirectory_)~cb3f2e.md) — Appends a path component to the URL, specifying whether the resulting path is a directory. *(deprecated)*
- [`appending(component:directoryHint:)`](appending(component_directoryhint_)~d643b1.md) — Returns a URL by appending the specified path component to the URL, with a hint for handling directory awareness.
- [`appendingPathComponent(_:)`](appendingpathcomponent(__)~5c3c5e.md) — Returns a URL by appending the specified path component to self. *(deprecated)*
- [`appendingPathComponent(_:isDirectory:)`](appendingpathcomponent(__isdirectory_)~931b3e.md) — Returns a URL by appending the specified path component to self, specifying whether the resulting path is a directory. *(deprecated)*
- [`append(components:directoryHint:)`](append(components_directoryhint_)~49e989.md) — Appends multiple path components to the URL, with a hint for handling directory awareness.
- [`appending(components:directoryHint:)`](appending(components_directoryhint_)~41ed14.md) — Returns a new URL by appending multiple path components to the URL, with a hint for handling directory awareness.
- [`appendPathComponent(_:conformingTo:)`](appendpathcomponent(__conformingto_)~a22369.md) — Appends a path component to the URL that conforms to a uniform type identifier.
- [`appendingPathComponent(_:conformingTo:)`](appendingpathcomponent(__conformingto_)~2a0848.md) — Returns a URL by appending the specified path component that conforms to a uniform type identifier.
