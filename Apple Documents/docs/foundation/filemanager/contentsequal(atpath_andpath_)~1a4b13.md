---
title: "contentsEqual(atPath:andPath:)"
path: /documentation/foundation/filemanager/contentsequal(atpath:andpath:)
url: https://developer.apple.com/documentation/foundation/filemanager/contentsequal(atpath:andpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# contentsEqual(atPath:andPath:)

*Instance Method*

Returns a Boolean value that indicates whether the files or directories in specified paths have the same contents.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func contentsEqual(atPath path1: String, andPath path2: String) -> Bool
```

## Parameters

- `path1`: The path of a file or directory to compare with the contents of `path2`.
- `path2`: The path of a file or directory to compare with the contents of `path1`.

## Return Value

[`true`](../../swift/true.md) if file or directory specified in `path1` has the same contents as that specified in `path2`, otherwise [`false`](../../swift/false.md).

## Discussion

If `path1` and `path2` are directories, the contents are the list of files and subdirectories each contains—contents of subdirectories are also compared. For files, this method checks to see if they’re the same file, then compares their size, and finally compares their contents. This method does not traverse symbolic links, but compares the links themselves.

## See Also

### Getting and comparing file contents

- [`contents(atPath:)`](contents(atpath_)~5def92.md) — Returns the contents of the file at the specified path.
