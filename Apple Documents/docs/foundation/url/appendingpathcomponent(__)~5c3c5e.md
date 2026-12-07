---
title: "appendingPathComponent(_:)"
path: /documentation/foundation/url/appendingpathcomponent(_:)
url: https://developer.apple.com/documentation/foundation/url/appendingpathcomponent(_:)
kind: method
module: Foundation
platforms: "iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 8.0+ (deprecated 27.2), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# appendingPathComponent(_:)

*Instance Method*

Returns a URL by appending the specified path component to self.

**Availability:** iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 8.0+ (deprecated 27.2), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func appendingPathComponent(_ pathComponent: String) -> URL
```

## Parameters

- `pathComponent`: The path component to add.

## Discussion

For file URLs, this method may perform file system I/O to determine if the path component is a directory, and, if so, it appends a trailing slash `/`. Use [`appendingPathComponent(_:isDirectory:)`](appendingpathcomponent(__isdirectory_)~931b3e.md) if you know the component’s file system object type in advance.

New code should use [`appending(path:directoryHint:)`](appending(path_directoryhint_)~33ae75.md) instead of this method.

## See Also

### Adding path components

- [`append(path:directoryHint:)`](append(path_directoryhint_)~dfa8cc.md) — Appends a path to the URL, with a hint for handling directory awareness.
- [`append(component:directoryHint:)`](append(component_directoryhint_)~8258b6.md) — Appends a path component to the URL, with a hint for handling directory awareness.
- [`appendPathComponent(_:)`](appendpathcomponent(__)~cc7a72.md) — Appends a path component to the URL. *(deprecated)*
- [`appendPathComponent(_:isDirectory:)`](appendpathcomponent(__isdirectory_)~cb3f2e.md) — Appends a path component to the URL, specifying whether the resulting path is a directory. *(deprecated)*
- [`appending(path:directoryHint:)`](appending(path_directoryhint_)~33ae75.md) — Returns a URL by appending the specified path to the URL, with a hint for handling directory awareness.
- [`appending(component:directoryHint:)`](appending(component_directoryhint_)~d643b1.md) — Returns a URL by appending the specified path component to the URL, with a hint for handling directory awareness.
- [`appendingPathComponent(_:isDirectory:)`](appendingpathcomponent(__isdirectory_)~931b3e.md) — Returns a URL by appending the specified path component to self, specifying whether the resulting path is a directory. *(deprecated)*
- [`append(components:directoryHint:)`](append(components_directoryhint_)~49e989.md) — Appends multiple path components to the URL, with a hint for handling directory awareness.
- [`appending(components:directoryHint:)`](appending(components_directoryhint_)~41ed14.md) — Returns a new URL by appending multiple path components to the URL, with a hint for handling directory awareness.
- [`appendPathComponent(_:conformingTo:)`](appendpathcomponent(__conformingto_)~a22369.md) — Appends a path component to the URL that conforms to a uniform type identifier.
- [`appendingPathComponent(_:conformingTo:)`](appendingpathcomponent(__conformingto_)~2a0848.md) — Returns a URL by appending the specified path component that conforms to a uniform type identifier.
