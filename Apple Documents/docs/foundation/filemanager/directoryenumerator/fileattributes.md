---
title: "fileAttributes"
path: /documentation/foundation/filemanager/directoryenumerator/fileattributes
url: https://developer.apple.com/documentation/foundation/filemanager/directoryenumerator/fileattributes
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileAttributes

*Instance Property*

A dictionary with the attributes of the most recently returned file or subdirectory (as referenced by the pathname).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var fileAttributes: [FileAttributeKey : Any]? { get }
```

## Discussion

See the description of the [`fileAttributes(atPath:traverseLink:)`](../fileattributes(atpath_traverselink_)~590d1c.md) method of [`FileManager`](../../filemanager.md) for details on obtaining the attributes from the dictionary.

## See Also

### Getting File and Directory Attributes

- [`directoryAttributes`](directoryattributes.md) — A dictionary with the attributes of the directory at which enumeration started.
- [`level`](level.md) — The number of levels deep the current object is in the directory hierarchy being enumerated.
