---
title: "changeCurrentDirectoryPath(_:)"
path: /documentation/foundation/filemanager/changecurrentdirectorypath(_:)
url: https://developer.apple.com/documentation/foundation/filemanager/changecurrentdirectorypath(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# changeCurrentDirectoryPath(_:)

*Instance Method*

Changes the path of the current working directory to the specified path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func changeCurrentDirectoryPath(_ path: String) -> Bool
```

## Parameters

- `path`: The path of the directory to which to change.

## Return Value

[`true`](../../swift/true.md) if successful, otherwise [`false`](../../swift/false.md).

## Discussion

All relative pathnames refer implicitly to the current working directory.

> **Warning**
>
>  This method changes the current working directory for the current process, not just the receiver.

## See Also

### Related Documentation

- [`fileExists(atPath:isDirectory:)`](fileexists(atpath_isdirectory_)~c9e3e1.md) — Returns a Boolean value that indicates whether a file or directory exists at a specified path.
- [`contentsOfDirectory(atPath:)`](contentsofdirectory(atpath_)~e631cc.md) — Performs a shallow search of the specified directory and returns the paths of any contained items.

### Managing the current directory

- [`currentDirectoryPath`](currentdirectorypath.md) — The path to the program’s current directory.
