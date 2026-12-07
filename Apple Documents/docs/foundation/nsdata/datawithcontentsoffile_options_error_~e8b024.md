---
title: "dataWithContentsOfFile:options:error:"
path: /documentation/foundation/nsdata/datawithcontentsoffile:options:error:
url: https://developer.apple.com/documentation/foundation/nsdata/datawithcontentsoffile:options:error:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dataWithContentsOfFile:options:error:

*Type Method*

Creates a data object by reading every byte from the file at a given path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) dataWithContentsOfFile:(NSString *) path options:(NSDataReadingOptions) readOptionsMask error:(NSError **) errorPtr;
```

## Parameters

- `path`: The absolute path of the file from which to read data.
- `readOptionsMask`: A mask that specifies options for reading the data. Constant components are described in [`NSData.ReadingOptions`](readingoptions.md).
- `errorPtr`: If an error occurs, upon return contains an error object that describes the problem.

## Discussion

This method returns `nil` if the data object could not be created. In this case, `errorPtr` will contain an [`NSError`](../nserror.md) indicating the problem.

## See Also

### Reading Data from a File

- [`dataWithContentsOfFile:`](datawithcontentsoffile_~db9965.md) — Creates a data object by reading every byte from the file at a given path.
- [`init(contentsOfFile:)`](init(contentsoffile_)~e5815b.md) — Initializes a data object with the content of the file at a given path.
- [`init(contentsOfFile:options:)`](init(contentsoffile_options_)~061d9e.md) — Initializes a data object with the content of the file at a given path.
- [`NSData.ReadingOptions`](readingoptions.md) — Options for methods used to read data objects.
- [`init(contentsOfMappedFile:)`](init(contentsofmappedfile_)~5875a7.md) — Initializes a data object with the contents of the mapped file specified by a given path. *(deprecated)*
- [`dataWithContentsOfMappedFile(_:)`](datawithcontentsofmappedfile(__)~461aed.md) — Creates a data object from the mapped file at a given path. *(deprecated)*
