---
title: "directoryAttributes"
path: /documentation/foundation/filemanager/directoryenumerator/directoryattributes
url: https://developer.apple.com/documentation/foundation/filemanager/directoryenumerator/directoryattributes
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# directoryAttributes

*Instance Property*

A dictionary with the attributes of the directory at which enumeration started.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var directoryAttributes: [FileAttributeKey : Any]? { get }
```

## Discussion

See the description of the [`fileAttributes(atPath:traverseLink:)`](../fileattributes(atpath_traverselink_)~590d1c.md) method of [`FileManager`](../../filemanager.md) for details on obtaining the attributes from the dictionary.

## See Also

### Related Documentation

- [`createDirectory(atPath:attributes:)`](../createdirectory(atpath_attributes_)~004009.md) — Creates a directory (without contents) at a given path with given attributes. *(deprecated)*

### Getting File and Directory Attributes

- [`fileAttributes`](fileattributes.md) — A dictionary with the attributes of the most recently returned file or subdirectory (as referenced by the pathname).
- [`level`](level.md) — The number of levels deep the current object is in the directory hierarchy being enumerated.
