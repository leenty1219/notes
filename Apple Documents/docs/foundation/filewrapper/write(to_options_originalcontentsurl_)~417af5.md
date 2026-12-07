---
title: "write(to:options:originalContentsURL:)"
path: /documentation/foundation/filewrapper/write(to:options:originalcontentsurl:)
url: https://developer.apple.com/documentation/foundation/filewrapper/write(to:options:originalcontentsurl:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# write(to:options:originalContentsURL:)

*Instance Method*

Recursively writes the entire contents of a file wrapper to a given file-system URL.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func write(to url: URL, options: FileWrapper.WritingOptions = [], originalContentsURL: URL?) throws
```

## Parameters

- `url`: URL of the file-system node to which the file wrapper’s contents are written.
- `options`: Option flags for writing to the node located at `url`. See [`FileWrapper.WritingOptions`](writingoptions.md) for possible values.
- `originalContentsURL`: The location of a previous revision of the contents being written. The default implementation of this method attempts to avoid unnecessary I/O by writing hard links to regular files instead of actually writing out their contents when the contents have not changed.  The child file wrappers must return accurate values when its [`filename`](filename.md) property is accessed for this to work. Use the `NSFileWrapperWritingWithNameUpdating` writing option to increase the likelihood of that.

  Specify `nil` for this parameter if there is no earlier version of the contents or if you want to ensure that all the contents are written to files.

## Discussion

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Related Documentation

- [`read(from:options:)`](read(from_options_)~2dff49.md) — Recursively rereads the entire contents of a file wrapper from the specified location on disk.
- [`filename`](filename.md) — The filename of the file wrapper object

### Writing Files

- [`write(toFile:atomically:updateFilenames:)`](write(tofile_atomically_updatefilenames_)~9121f0.md) — Writes a file wrapper’s contents to a given file-system node. *(deprecated)*
