---
title: "string(withFileSystemRepresentation:length:)"
path: /documentation/foundation/filemanager/string(withfilesystemrepresentation:length:)
url: https://developer.apple.com/documentation/foundation/filemanager/string(withfilesystemrepresentation:length:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(withFileSystemRepresentation:length:)

*Instance Method*

Returns an [`NSString`](../nsstring.md) object whose contents are derived from the specified C-string path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(withFileSystemRepresentation str: UnsafePointer<CChar>, length len: Int) -> String
```

## Parameters

- `str`: A C string representation of a pathname.
- `len`: The number of characters in `string`.

## Return Value

An [`NSString`](../nsstring.md) object converted from the C-string representation `string` with length `len` of a pathname in the current file system.

## Discussion

Use this method if your code receives paths as C strings from system routines.

## See Also

### Converting file paths to strings

- [`fileSystemRepresentation(withPath:)`](filesystemrepresentation(withpath_)~969b66.md) — Returns a C-string representation of a given path that properly encodes Unicode strings for use by the file system.
