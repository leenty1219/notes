---
title: "level"
path: /documentation/foundation/filemanager/directoryenumerator/level
url: https://developer.apple.com/documentation/foundation/filemanager/directoryenumerator/level
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# level

*Instance Property*

The number of levels deep the current object is in the directory hierarchy being enumerated.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var level: Int { get }
```

## Discussion

The number of levels, with the directory passed to [`enumeratorAtURL:includingPropertiesForKeys:options:errorHandler:`](../../nsfilemanager/enumeratoraturl_includingpropertiesforkeys_options_errorhandler_~3b4240.md) (`NSFileManager`) considered to be level `0`.

## See Also

### Getting File and Directory Attributes

- [`directoryAttributes`](directoryattributes.md) — A dictionary with the attributes of the directory at which enumeration started.
- [`fileAttributes`](fileattributes.md) — A dictionary with the attributes of the most recently returned file or subdirectory (as referenced by the pathname).
