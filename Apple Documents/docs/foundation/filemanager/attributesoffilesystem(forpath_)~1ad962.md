---
title: "attributesOfFileSystem(forPath:)"
path: /documentation/foundation/filemanager/attributesoffilesystem(forpath:)
url: https://developer.apple.com/documentation/foundation/filemanager/attributesoffilesystem(forpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# attributesOfFileSystem(forPath:)

*Instance Method*

Returns a dictionary that describes the attributes of the mounted file system on which a given path resides.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func attributesOfFileSystem(forPath path: String) throws -> [FileAttributeKey : Any]
```

## Parameters

- `path`: Any pathname within the mounted file system.

## Return Value

A dictionary object that describes the attributes of the mounted file system on which `path` resides. See `File-System Attribute Keys` for a description of the keys available in the dictionary.

## Mentioned in

- [About Apple File System](../about-apple-file-system.md)

## Discussion

This method does not traverse a terminal symbolic link.

> **Handling Errors in Swift**
>
>  In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Getting and setting attributes

- [`componentsToDisplay(forPath:)`](componentstodisplay(forpath_)~2c254e.md) — Returns an array of strings representing the user-visible components of a given path.
- [`displayName(atPath:)`](displayname(atpath_)~ecc4fe.md) — Returns the display name of the file or directory at a specified path.
- [`attributesOfItem(atPath:)`](attributesofitem(atpath_)~9cff63.md) — Returns the attributes of the item at a given path.
- [`setAttributes(_:ofItemAtPath:)`](setattributes(__ofitematpath_)~eb052f.md) — Sets the attributes of the specified file or directory.
