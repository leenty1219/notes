---
title: "fileExists(atPath:)"
path: /documentation/foundation/filemanager/fileexists(atpath:)
url: https://developer.apple.com/documentation/foundation/filemanager/fileexists(atpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileExists(atPath:)

*Instance Method*

Returns a Boolean value that indicates whether a file or directory exists at a specified path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func fileExists(atPath path: String) -> Bool
```

## Parameters

- `path`: The path of the file or directory. If `path` begins with a tilde (`~`), it must first be expanded with [`expandingTildeInPath`](../nsstring/expandingtildeinpath.md); otherwise, this method returns [`false`](../../swift/false.md).

  App Sandbox does not restrict which path values may be passed to this parameter.

## Return Value

[`true`](../../swift/true.md) if a file at the specified path exists, or [`false`](../../swift/false.md) if the file does not exist or its existence could not be determined.

## Discussion

If the file at `path` is inaccessible to your app, perhaps because one or more parent directories are inaccessible, this method returns [`false`](../../swift/false.md). If the final element in `path` specifies a symbolic link, this method traverses the link and returns [`true`](../../swift/true.md) or [`false`](../../swift/false.md) based on the existence of the file at the link destination.

> **Note**
>
>  Attempting to predicate behavior based on the current state of the file system or a particular file on the file system is not recommended. Doing so can cause odd behavior or race conditions. It’s far better to attempt an operation (such as loading a file or creating a directory), check for errors, and handle those errors gracefully than it is to try to figure out ahead of time whether the operation will succeed. For more information on file-system race conditions, see [Race Conditions and Secure File Operations](https://developer.apple.com/library/archive/documentation/Security/Conceptual/SecureCodingGuide/Articles/RaceConditions.html#//apple_ref/doc/uid/TP40002585) in [Secure Coding Guide](https://developer.apple.com/library/archive/documentation/Security/Conceptual/SecureCodingGuide/Introduction.html#//apple_ref/doc/uid/TP40002415).

## See Also

### Related Documentation

- [`checkResourceIsReachableAndReturnError(_:)`](../nsurl/checkresourceisreachableandreturnerror(__)~7c31cd.md) — Returns whether the resource pointed to by a file URL can be reached.

### Determining access to files

- [`fileExists(atPath:isDirectory:)`](fileexists(atpath_isdirectory_)~c9e3e1.md) — Returns a Boolean value that indicates whether a file or directory exists at a specified path.
- [`isReadableFile(atPath:)`](isreadablefile(atpath_)~b32827.md) — Returns a Boolean value that indicates whether the invoking object appears able to read a specified file.
- [`isWritableFile(atPath:)`](iswritablefile(atpath_)~159ac4.md) — Returns a Boolean value that indicates whether the invoking object appears able to write to a specified file.
- [`isExecutableFile(atPath:)`](isexecutablefile(atpath_)~38b842.md) — Returns a Boolean value that indicates whether the operating system appears able to execute a specified file.
- [`isDeletableFile(atPath:)`](isdeletablefile(atpath_)~973525.md) — Returns a Boolean value that indicates whether the invoking object appears able to delete a specified file.
