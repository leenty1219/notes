---
title: "createSymbolicLink(at:withDestinationURL:)"
path: /documentation/foundation/filemanager/createsymboliclink(at:withdestinationurl:)
url: https://developer.apple.com/documentation/foundation/filemanager/createsymboliclink(at:withdestinationurl:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# createSymbolicLink(at:withDestinationURL:)

*Instance Method*

Creates a symbolic link at the specified URL that points to an item at the given URL.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func createSymbolicLink(at url: URL, withDestinationURL destURL: URL) throws
```

## Parameters

- `url`: The file URL at which to create the new symbolic link. The last path component of the URL issued as the name of the link.
- `destURL`: The file URL that contains the item to be pointed to by the link. In other words, this is the destination of the link.

## Discussion

This method does not traverse symbolic links contained in `destURL`, making it possible to create symbolic links to locations that do not yet exist. Also, if the final path component in `url` is a symbolic link, that link is not followed.

> **Handling Errors in Swift**
>
>  In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Creating symbolic and hard links

- [`createSymbolicLink(atPath:withDestinationPath:)`](createsymboliclink(atpath_withdestinationpath_)~264c1d.md) — Creates a symbolic link that points to the specified destination.
- [`linkItem(at:to:)`](linkitem(at_to_)~36f196.md) — Creates a hard link between the items at the specified URLs.
- [`linkItem(atPath:toPath:)`](linkitem(atpath_topath_)~da1509.md) — Creates a hard link between the items at the specified paths.
- [`destinationOfSymbolicLink(atPath:)`](destinationofsymboliclink(atpath_)~a5e734.md) — Returns the path of the item pointed to by a symbolic link.
