---
title: "regularFileContents"
path: /documentation/foundation/filewrapper/regularfilecontents
url: https://developer.apple.com/documentation/foundation/filewrapper/regularfilecontents
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# regularFileContents

*Instance Property*

The contents of the file-system node associated with a regular-file file wrapper.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var regularFileContents: Data? { get }
```

## Discussion

This property may contain `nil` if the user modifies the file after you call [`read(from:options:)`](read(from_options_)~2dff49.md) or [`init(url:options:)`](init(url_options_)-70161~97c989.md) but before [`FileWrapper`](../filewrapper.md) has read the contents of the file. Use the [`immediate`](readingoptions/immediate.md) reading option to reduce the likelihood of that problem.

### Special Considerations

This property raises `NSInternalInconsistencyException` if the file wrapper object is not a regular-file file wrapper.

## See Also

### Related Documentation

- [`read(from:options:)`](read(from_options_)~2dff49.md) — Recursively rereads the entire contents of a file wrapper from the specified location on disk.
- [`init(regularFileWithContents:)`](init(regularfilewithcontents_)~44c146.md) — Initializes the receiver as a regular-file file wrapper.

### Accessing Files

- [`filename`](filename.md) — The filename of the file wrapper object
- [`preferredFilename`](preferredfilename.md) — The preferred filename for the file wrapper object.
- [`fileAttributes`](fileattributes.md) — A dictionary of file attributes.
