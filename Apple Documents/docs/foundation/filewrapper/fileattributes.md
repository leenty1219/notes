---
title: "fileAttributes"
path: /documentation/foundation/filewrapper/fileattributes
url: https://developer.apple.com/documentation/foundation/filewrapper/fileattributes
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileAttributes

*Instance Property*

A dictionary of file attributes.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var fileAttributes: [String : Any] { get set }
```

## Discussion

The file attributes’ dictionary is the same format as that returned by [`attributesOfItem(atPath:)`](../filemanager/attributesofitem(atpath_)~9cff63.md) (`NSFileManager`).

## See Also

### Accessing Files

- [`filename`](filename.md) — The filename of the file wrapper object
- [`preferredFilename`](preferredfilename.md) — The preferred filename for the file wrapper object.
- [`regularFileContents`](regularfilecontents.md) — The contents of the file-system node associated with a regular-file file wrapper.
