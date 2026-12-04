---
title: "dataWithContentsOfMappedFile(_:)"
path: /documentation/foundation/nsdata/datawithcontentsofmappedfile(_:)
url: https://developer.apple.com/documentation/foundation/nsdata/datawithcontentsofmappedfile(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# dataWithContentsOfMappedFile(_:)

*Type Method*

Creates a data object from the mapped file at a given path.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
class func dataWithContentsOfMappedFile(_ path: String) -> Any?
```

## Parameters

- `path`: The absolute path of the file from which to read data.

## Discussion

This method returns `nil` if the data object could not be created

Because of file mapping restrictions, this method should only be used if the file is guaranteed to exist for the duration of the data object’s existence. It is generally safer to use the [`dataWithContentsOfFile:`](datawithcontentsoffile_~db9965.md) method.

This methods assumes mapped files are available from the underlying operating system. A mapped file uses virtual memory techniques to avoid copying pages of the file into memory until they are actually needed.

## See Also

### Reading Data from a File

- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes a data object with the content of the file at a given path.
- [`init(contentsOfFile:options:)`](init(contentsoffile_options_)~061d9e.md) — Initializes a data object with the content of the file at a given path.
- [`NSData.ReadingOptions`](readingoptions.md) — Options for methods used to read data objects.
- [`init(contentsOfMappedFile:)`](init(contentsofmappedfile_)~5875a7.md) — Initializes a data object with the contents of the mapped file specified by a given path. *(deprecated)*
