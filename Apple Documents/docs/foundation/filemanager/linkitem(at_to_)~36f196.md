---
title: "linkItem(at:to:)"
path: /documentation/foundation/filemanager/linkitem(at:to:)
url: https://developer.apple.com/documentation/foundation/filemanager/linkitem(at:to:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# linkItem(at:to:)

*Instance Method*

Creates a hard link between the items at the specified URLs.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func linkItem(at srcURL: URL, to dstURL: URL) throws
```

## Parameters

- `srcURL`: The file URL that identifies the source of the link. The URL in this parameter must not be a file reference URL; it must specify the actual path to the item. The value in this parameter must not be `nil`.
- `dstURL`: The file URL that specifies where you want to create the hard link. The URL in this parameter must not be a file reference URL; it must specify the actual path to the item. The value in this parameter must not be `nil`.

## Discussion

Use this method to create hard links between files in the current file system. If `srcURL` is a directory, this method creates a new directory at `dstURL` and then creates hard links for the items in that directory. If `srcURL` is (or contains) a symbolic link, the symbolic link is copied and not converted to a hard link at `dstURL`.

Prior to linking each item, the file manager asks its delegate if it should actually create the link. It does this by calling the [`fileManager(_:shouldLinkItemAt:to:)`](../filemanagerdelegate/filemanager(__shouldlinkitemat_to_)~221956.md) method; if that method is not implemented it calls the [`fileManager(_:shouldLinkItemAtPath:toPath:)`](../filemanagerdelegate/filemanager(__shouldlinkitematpath_topath_)~d0e9b2.md) method instead. If the delegate method returns [`true`](../../swift/true.md), or if the delegate does not implement the appropriate methods, the file manager creates the hard link. If there is an error linking one out of several items, the file manager may also call the delegate’s [`fileManager(_:shouldProceedAfterError:linkingItemAt:to:)`](../filemanagerdelegate/filemanager(__shouldproceedaftererror_linkingitemat_to_)~225b99.md) or [`fileManager(_:shouldProceedAfterError:linkingItemAtPath:toPath:)`](../filemanagerdelegate/filemanager(__shouldproceedaftererror_linkingitematpath_topath_)~28c1d4.md) method to determine how to proceed.

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Creating symbolic and hard links

- [`createSymbolicLink(at:withDestinationURL:)`](createsymboliclink(at_withdestinationurl_)~dd0a51.md) — Creates a symbolic link at the specified URL that points to an item at the given URL.
- [`createSymbolicLink(atPath:withDestinationPath:)`](createsymboliclink(atpath_withdestinationpath_)~264c1d.md) — Creates a symbolic link that points to the specified destination.
- [`linkItem(atPath:toPath:)`](linkitem(atpath_topath_)~da1509.md) — Creates a hard link between the items at the specified paths.
- [`destinationOfSymbolicLink(atPath:)`](destinationofsymboliclink(atpath_)~a5e734.md) — Returns the path of the item pointed to by a symbolic link.
