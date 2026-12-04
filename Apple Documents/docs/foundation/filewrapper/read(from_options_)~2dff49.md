---
title: "read(from:options:)"
path: /documentation/foundation/filewrapper/read(from:options:)
url: https://developer.apple.com/documentation/foundation/filewrapper/read(from:options:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# read(from:options:)

*Instance Method*

Recursively rereads the entire contents of a file wrapper from the specified location on disk.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func read(from url: URL, options: FileWrapper.ReadingOptions = []) throws
```

## Parameters

- `url`: URL of the file-system node corresponding to the file wrapper.
- `options`: Option flags for reading the node located at `url`. See [`FileWrapper.ReadingOptions`](readingoptions.md) for possible values.

## Discussion

When reading a directory, children are added and removed as necessary to match the file system.

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Related Documentation

- [`fileWrappers`](filewrappers.md) — The file wrappers contained by a directory file wrapper.
- [`init(url:options:)`](init(url_options_)-70161~97c989.md) — Initializes a file wrapper instance whose kind is determined by the type of file-system node located by the URL.
- [`filename`](filename.md) — The filename of the file wrapper object
- [`fileAttributes`](fileattributes.md) — A dictionary of file attributes.
- [`write(to:options:originalContentsURL:)`](write(to_options_originalcontentsurl_)~417af5.md) — Recursively writes the entire contents of a file wrapper to a given file-system URL.

### Updating File Wrappers

- [`needsToBeUpdated(fromPath:)`](needstobeupdated(frompath_)~047baa.md) — Indicates whether the file wrapper needs to be updated to match a given file-system node. *(deprecated)*
- [`matchesContents(of:)`](matchescontents(of_)~bdcabd.md) — Indicates whether the contents of a file wrapper matches a directory, regular file, or symbolic link on disk.
- [`update(fromPath:)`](update(frompath_)~6c38e8.md) — Updates the file wrapper to match a given file-system node. *(deprecated)*
