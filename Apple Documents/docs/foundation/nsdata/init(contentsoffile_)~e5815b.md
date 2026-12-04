---
title: "init(contentsOfFile:)"
path: /documentation/foundation/nsdata/init(contentsoffile:)
url: https://developer.apple.com/documentation/foundation/nsdata/init(contentsoffile:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(contentsOfFile:)

*Initializer*

Initializes a data object with the content of the file at a given path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(contentsOfFile path: String)
```

## Parameters

- `path`: The absolute path of the file from which to read data.

## Return Value

A data object initialized by reading into it the data from the file specified by `path`.

## Discussion

This method is equivalent to [`init(contentsOfFile:options:)`](init(contentsoffile_options_)~061d9e.md) with no options.

## See Also

### Reading Data from a File

- [`init(contentsOfFile:options:)`](init(contentsoffile_options_)~061d9e.md) — Initializes a data object with the content of the file at a given path.
- [`NSData.ReadingOptions`](readingoptions.md) — Options for methods used to read data objects.
- [`init(contentsOfMappedFile:)`](init(contentsofmappedfile_)~5875a7.md) — Initializes a data object with the contents of the mapped file specified by a given path. *(deprecated)*
- [`dataWithContentsOfMappedFile(_:)`](datawithcontentsofmappedfile(__)~461aed.md) — Creates a data object from the mapped file at a given path. *(deprecated)*
