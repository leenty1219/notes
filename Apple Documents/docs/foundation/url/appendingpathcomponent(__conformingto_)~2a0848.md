---
title: "appendingPathComponent(_:conformingTo:)"
path: /documentation/foundation/url/appendingpathcomponent(_:conformingto:)
url: https://developer.apple.com/documentation/foundation/url/appendingpathcomponent(_:conformingto:)
kind: method
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# appendingPathComponent(_:conformingTo:)

*Instance Method*

Returns a URL by appending the specified path component that conforms to a uniform type identifier.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
func appendingPathComponent(_ partialName: String, conformingTo contentType: UTType) -> URL
```

## Parameters

- `partialName`: The name of path component without the type.
- `contentType`: A uniform type identifier that determines the default extension.

## Return Value

A new URL with the partial name and the type’s preferred extension appended.

## Discussion

Use this method when you want to mix partial input from a user or other source, and need to produce a complete filename suitable for that input. For example, if you download a file from the internet and know its MIME type, you can use this method to ensure the URL has the correct filename extension where you save the file.

If `partialName` already has a path extension, and that path extension is valid for file system objects of type `contentType`, the function doesn’t add an extension before appending it to the URL. For example, if the inputs are `puppy.jpg` and [`jpeg`](../../uniformtypeidentifiers/uttype-swift.struct/jpeg.md), respectively, the function returns a URL with an appended path component of `puppy.jpg`. However, if the inputs are `puppy.jpg` and [`plainText`](../../uniformtypeidentifiers/uttype-swift.struct/plaintext.md), respectively, the function returns a URL with an appended path component of `puppy.jpg.txt`. If you want to replace any existing path extension, use the [`deletePathExtension()`](deletepathextension().md) method first.

If the function can’t append the path component, it returns an unchanged URL.

> **Note**
>
>  The modified URL has a directory path if `contentType` conforms to [`directory`](../../uniformtypeidentifiers/uttype-swift.struct/directory.md).

For more information about types, see [`Uniform Type Identifiers`](../../uniformtypeidentifiers.md).

## See Also

### Adding path components

- [`append(path:directoryHint:)`](append(path_directoryhint_)~dfa8cc.md) — Appends a path to the URL, with a hint for handling directory awareness.
- [`append(component:directoryHint:)`](append(component_directoryhint_)~8258b6.md) — Appends a path component to the URL, with a hint for handling directory awareness.
- [`appendPathComponent(_:)`](appendpathcomponent(__)~cc7a72.md) — Appends a path component to the URL. *(deprecated)*
- [`appendPathComponent(_:isDirectory:)`](appendpathcomponent(__isdirectory_)~cb3f2e.md) — Appends a path component to the URL, specifying whether the resulting path is a directory. *(deprecated)*
- [`appending(path:directoryHint:)`](appending(path_directoryhint_)~33ae75.md) — Returns a URL by appending the specified path to the URL, with a hint for handling directory awareness.
- [`appending(component:directoryHint:)`](appending(component_directoryhint_)~d643b1.md) — Returns a URL by appending the specified path component to the URL, with a hint for handling directory awareness.
- [`appendingPathComponent(_:)`](appendingpathcomponent(__)~5c3c5e.md) — Returns a URL by appending the specified path component to self. *(deprecated)*
- [`appendingPathComponent(_:isDirectory:)`](appendingpathcomponent(__isdirectory_)~931b3e.md) — Returns a URL by appending the specified path component to self, specifying whether the resulting path is a directory. *(deprecated)*
- [`append(components:directoryHint:)`](append(components_directoryhint_)~49e989.md) — Appends multiple path components to the URL, with a hint for handling directory awareness.
- [`appending(components:directoryHint:)`](appending(components_directoryhint_)~41ed14.md) — Returns a new URL by appending multiple path components to the URL, with a hint for handling directory awareness.
- [`appendPathComponent(_:conformingTo:)`](appendpathcomponent(__conformingto_)~a22369.md) — Appends a path component to the URL that conforms to a uniform type identifier.
