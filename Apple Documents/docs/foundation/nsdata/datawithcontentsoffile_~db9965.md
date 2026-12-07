---
title: "dataWithContentsOfFile:"
path: /documentation/foundation/nsdata/datawithcontentsoffile:
url: https://developer.apple.com/documentation/foundation/nsdata/datawithcontentsoffile:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dataWithContentsOfFile:

*Type Method*

Creates a data object by reading every byte from the file at a given path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) dataWithContentsOfFile:(NSString *) path;
```

## Parameters

- `path`: The absolute path of the file from which to read data.

## Discussion

This method returns `nil` if the data object could not be created. If you need to know the reason for failure, use [`dataWithContentsOfFile:options:error:`](datawithcontentsoffile_options_error_~e8b024.md).

This method is equivalent to calling [`dataWithContentsOfFile:options:error:`](datawithcontentsoffile_options_error_~e8b024.md) and passing no options.

A sample using this method can be found in [Working With Binary Data](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/BinaryData/Tasks/WorkingBinaryData.html#//apple_ref/doc/uid/20000717).

## See Also

### Reading Data from a File

- [`dataWithContentsOfFile:options:error:`](datawithcontentsoffile_options_error_~e8b024.md) — Creates a data object by reading every byte from the file at a given path.
- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes a data object with the content of the file at a given path.
- [`init(contentsOfFile:options:)`](init(contentsoffile_options_)~061d9e.md) — Initializes a data object with the content of the file at a given path.
- [`NSData.ReadingOptions`](readingoptions.md) — Options for methods used to read data objects.
- [`init(contentsOfMappedFile:)`](init(contentsofmappedfile_)~5875a7.md) — Initializes a data object with the contents of the mapped file specified by a given path. *(deprecated)*
- [`dataWithContentsOfMappedFile(_:)`](datawithcontentsofmappedfile(__)~461aed.md) — Creates a data object from the mapped file at a given path. *(deprecated)*
