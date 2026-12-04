---
title: "fileSystemRepresentation(withPath:)"
path: /documentation/foundation/filemanager/filesystemrepresentation(withpath:)
url: https://developer.apple.com/documentation/foundation/filemanager/filesystemrepresentation(withpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileSystemRepresentation(withPath:)

*Instance Method*

Returns a C-string representation of a given path that properly encodes Unicode strings for use by the file system.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func fileSystemRepresentation(withPath path: String) -> UnsafePointer<CChar>
```

## Parameters

- `path`: A string object containing a path to a file. This parameter must not be `nil` or contain the empty string.

## Return Value

A C-string representation of `path` that properly encodes Unicode strings for use by the file system.

## Discussion

Use this method if your code calls system routines that expect C-string path arguments. If you use the C string beyond the scope of the current autorelease pool, you must copy it.

This method raises an exception if `path` is `nil` or contains the empty string. This method also throws an exception if the conversion of the string fails.

## See Also

### Converting file paths to strings

- [`string(withFileSystemRepresentation:length:)`](string(withfilesystemrepresentation_length_)~9fa4ef.md) — Returns an [`NSString`](../nsstring.md) object whose contents are derived from the specified C-string path.
