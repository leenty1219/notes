---
title: "appendingPathComponent(_:isDirectory:)"
path: /documentation/foundation/url/appendingpathcomponent(_:isdirectory:)
url: https://developer.apple.com/documentation/foundation/url/appendingpathcomponent(_:isdirectory:)
kind: method
module: Foundation
platforms: "iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 8.0+ (deprecated 27.2), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# appendingPathComponent(_:isDirectory:)

*Instance Method*

Returns a URL by appending the specified path component to self, specifying whether the resulting path is a directory.

**Availability:** iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 8.0+ (deprecated 27.2), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func appendingPathComponent(_ pathComponent: String, isDirectory: Bool) -> URL
```

## Parameters

- `pathComponent`: The path component to add.
- `isDirectory`: If `true`, the method treats the path component as a directory.

## Return Value

A new URL with the path component appended.

## Discussion

The URL syntax for a directory and for a file at otherwise the same location are slightly different — directory URLs must end in `/`. If you append the path component `second` to the URL `http://www.example.com/first/`, if `isDirectory` is `true`, the resulting URL is `http://www.example.com/first/second/.` If `isDirectory` is `false`, the resulting URL is `http://www.example.com/first/second`.

This difference is particularly important if you resolve another URL against this new URL. For example, the path component `file.html` relative to `http://www.example.com/first/second` is `http://www.apple.com/first/file.html`, whereas relative to `http://www.example.com/first/second/`, it’s `http://www.example.com/first/second/file.html`.

New code should use [`appending(path:directoryHint:)`](appending(path_directoryhint_)~33ae75.md) instead of this method.

## See Also

### Adding path components

- [`append(path:directoryHint:)`](append(path_directoryhint_)~dfa8cc.md) — Appends a path to the URL, with a hint for handling directory awareness.
- [`append(component:directoryHint:)`](append(component_directoryhint_)~8258b6.md) — Appends a path component to the URL, with a hint for handling directory awareness.
- [`appendPathComponent(_:)`](appendpathcomponent(__)~cc7a72.md) — Appends a path component to the URL. *(deprecated)*
- [`appendPathComponent(_:isDirectory:)`](appendpathcomponent(__isdirectory_)~cb3f2e.md) — Appends a path component to the URL, specifying whether the resulting path is a directory. *(deprecated)*
- [`appending(path:directoryHint:)`](appending(path_directoryhint_)~33ae75.md) — Returns a URL by appending the specified path to the URL, with a hint for handling directory awareness.
- [`appending(component:directoryHint:)`](appending(component_directoryhint_)~d643b1.md) — Returns a URL by appending the specified path component to the URL, with a hint for handling directory awareness.
- [`appendingPathComponent(_:)`](appendingpathcomponent(__)~5c3c5e.md) — Returns a URL by appending the specified path component to self. *(deprecated)*
- [`append(components:directoryHint:)`](append(components_directoryhint_)~49e989.md) — Appends multiple path components to the URL, with a hint for handling directory awareness.
- [`appending(components:directoryHint:)`](appending(components_directoryhint_)~41ed14.md) — Returns a new URL by appending multiple path components to the URL, with a hint for handling directory awareness.
- [`appendPathComponent(_:conformingTo:)`](appendpathcomponent(__conformingto_)~a22369.md) — Appends a path component to the URL that conforms to a uniform type identifier.
- [`appendingPathComponent(_:conformingTo:)`](appendingpathcomponent(__conformingto_)~2a0848.md) — Returns a URL by appending the specified path component that conforms to a uniform type identifier.
