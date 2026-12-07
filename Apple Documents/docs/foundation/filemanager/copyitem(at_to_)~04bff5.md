---
title: "copyItem(at:to:)"
path: /documentation/foundation/filemanager/copyitem(at:to:)
url: https://developer.apple.com/documentation/foundation/filemanager/copyitem(at:to:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# copyItem(at:to:)

*Instance Method*

Copies the file at the specified URL to a new location synchronously.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func copyItem(at srcURL: URL, to dstURL: URL) throws
```

## Parameters

- `srcURL`: The file URL that identifies the file you want to copy. The URL in this parameter must not be a file reference URL. This parameter must not be `nil`.
- `dstURL`: The URL at which to place the copy of `srcURL`. The URL in this parameter must not be a file reference URL and must include the name of the file in its new location. This parameter must not be `nil`.

## Mentioned in

- [About Apple File System](../about-apple-file-system.md)

## Discussion

When copying items, the current process must have permission to read the file or directory at `srcURL` and write the parent directory of `dstURL`. If the item at `srcURL` is a directory, this method copies the directory and all of its contents, including any hidden files. If a file with the same name already exists at `dstURL`, this method stops the copy attempt and returns an appropriate error. If the last component of `srcURL` is a symbolic link, only the link is copied to the new path.

Prior to copying each item, the file manager asks its delegate if it should actually do so. It does this by calling the [`fileManager(_:shouldCopyItemAt:to:)`](../filemanagerdelegate/filemanager(__shouldcopyitemat_to_)~677d41.md) method; if that method is not implemented (or the process is running in OS X 10.5 or earlier) it calls the [`fileManager(_:shouldCopyItemAtPath:toPath:)`](../filemanagerdelegate/filemanager(__shouldcopyitematpath_topath_)~2e4d8d.md) method instead. If the delegate method returns [`true`](../../swift/true.md), or if the delegate does not implement the appropriate methods, the file manager proceeds to copy the file or directory. If there is an error copying an item, the file manager may also call the delegate’s [`fileManager(_:shouldProceedAfterError:copyingItemAt:to:)`](../filemanagerdelegate/filemanager(__shouldproceedaftererror_copyingitemat_to_)~c9316f.md) or [`fileManager(_:shouldProceedAfterError:copyingItemAtPath:toPath:)`](../filemanagerdelegate/filemanager(__shouldproceedaftererror_copyingitematpath_topath_)~2d858e.md) method to determine how to proceed.

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Moving and copying items

- [`copyItem(atPath:toPath:)`](copyitem(atpath_topath_)~9685e9.md) — Copies the item at the specified path to a new location synchronously.
- [`moveItem(at:to:)`](moveitem(at_to_)~00f9c0.md) — Moves the file or directory at the specified URL to a new location synchronously.
- [`moveItem(atPath:toPath:)`](moveitem(atpath_topath_)~436591.md) — Moves the file or directory at the specified path to a new location synchronously.
