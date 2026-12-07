---
title: "init(contentsOfFile:options:)"
path: /documentation/foundation/nsdata/init(contentsoffile:options:)
url: https://developer.apple.com/documentation/foundation/nsdata/init(contentsoffile:options:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(contentsOfFile:options:)

*Initializer*

Initializes a data object with the content of the file at a given path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(contentsOfFile path: String, options readOptionsMask: NSData.ReadingOptions = []) throws
```

## Parameters

- `path`: The absolute path of the file from which to read data.
- `readOptionsMask`: A mask that specifies options for reading the data. Constant components are described in [`NSData.ReadingOptions`](readingoptions.md).

## Return Value

A data object initialized by reading into it the data from the file specified by `path`.

## Discussion

> **Handling Errors in Swift**
>
>  In Swift, this API is imported as an initializer and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Reading Data from a File

- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes a data object with the content of the file at a given path.
- [`NSData.ReadingOptions`](readingoptions.md) — Options for methods used to read data objects.
- [`init(contentsOfMappedFile:)`](init(contentsofmappedfile_)~5875a7.md) — Initializes a data object with the contents of the mapped file specified by a given path. *(deprecated)*
- [`dataWithContentsOfMappedFile(_:)`](datawithcontentsofmappedfile(__)~461aed.md) — Creates a data object from the mapped file at a given path. *(deprecated)*
