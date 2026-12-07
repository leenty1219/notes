---
title: "remove()"
path: /documentation/foundation/nsfileversion/remove()
url: https://developer.apple.com/documentation/foundation/nsfileversion/remove()
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# remove()

*Instance Method*

Remove this version object and its associated file from the version store.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func remove() throws
```

## Discussion

This method removes this version object and its file from the version store, freeing up the associated storage space. You must not call this method for the current file version—that is, the version object returned by the [`currentVersionOfItem(at:)`](currentversionofitem(at_)~a1bc59.md) method.

You should always remove file versions as part of a coordinated write operation to a file. In other words, always call this method from a block passed to a file coordinator object to initiate a write operation. Doing so ensures that no other processes are operating on the file while you remove the version information.

If successful, subsequent requests for the versions of the file do not include this version object (or any object with the same information). You can use this method to free up disk space by removing versions that are no longer needed.

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Replacing and Deleting Versions

- [`replaceItem(at:options:)`](replaceitem(at_options_)~fc5cf4.md) — Replace the contents of the specified file with the contents of the current version’s file.
- [`removeOtherVersionsOfItem(at:)`](removeotherversionsofitem(at_)~670240.md) — Removes all versions of a file, except the current one, from the version store.
