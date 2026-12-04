---
title: "init(contentsOfMappedFile:)"
path: /documentation/foundation/nsdata/init(contentsofmappedfile:)
url: https://developer.apple.com/documentation/foundation/nsdata/init(contentsofmappedfile:)
kind: init
module: Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# init(contentsOfMappedFile:)

*Initializer*

Initializes a data object with the contents of the mapped file specified by a given path.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
init?(contentsOfMappedFile path: String)
```

## Parameters

- `path`: The absolute path of the file from which to read data.

## Return Value

A data object initialized by reading into it the mapped file specified by `path`.

## See Also

### Reading Data from a File

- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes a data object with the content of the file at a given path.
- [`init(contentsOfFile:options:)`](init(contentsoffile_options_)~061d9e.md) — Initializes a data object with the content of the file at a given path.
- [`NSData.ReadingOptions`](readingoptions.md) — Options for methods used to read data objects.
- [`dataWithContentsOfMappedFile(_:)`](datawithcontentsofmappedfile(__)~461aed.md) — Creates a data object from the mapped file at a given path. *(deprecated)*
