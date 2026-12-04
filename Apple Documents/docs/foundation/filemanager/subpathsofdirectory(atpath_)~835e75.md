---
title: "subpathsOfDirectory(atPath:)"
path: /documentation/foundation/filemanager/subpathsofdirectory(atpath:)
url: https://developer.apple.com/documentation/foundation/filemanager/subpathsofdirectory(atpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# subpathsOfDirectory(atPath:)

*Instance Method*

Performs a deep enumeration of the specified directory and returns the paths of all of the contained subdirectories.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func subpathsOfDirectory(atPath path: String) throws -> [String]
```

## Parameters

- `path`: The path of the directory to list.

## Return Value

An array of strings, each containing the path of an item in the directory specified by `path`. When using Objective-C, returns `nil` if an error occurred.

## Discussion

This method recurses the specified directory and its subdirectories. The method skips the “`.`” and “`..`” directories at each level of the recursion.

Because this method recurses the directory’s contents, you might not want to use it in performance-critical code. Instead, consider using the [`enumeratorAtURL:includingPropertiesForKeys:options:errorHandler:`](../nsfilemanager/enumeratoraturl_includingpropertiesforkeys_options_errorhandler_~3b4240.md) or [`enumerator(atPath:)`](enumerator(atpath_)~4044b3.md) method to enumerate the directory contents yourself. Doing so gives you more control over the retrieval of items and more opportunities to complete the enumeration or perform other tasks at the same time.

> **Handling Errors in Swift**
>
>  In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Discovering directory contents

- [`contentsOfDirectory(at:includingPropertiesForKeys:options:)`](contentsofdirectory(at_includingpropertiesforkeys_options_)~4ccfb3.md) — Performs a shallow search of the specified directory and returns URLs for the contained items.
- [`contentsOfDirectory(atPath:)`](contentsofdirectory(atpath_)~e631cc.md) — Performs a shallow search of the specified directory and returns the paths of any contained items.
- [`enumerator(at:includingPropertiesForKeys:options:errorHandler:)`](enumerator(at_includingpropertiesforkeys_options_errorhandler_)~0abbd0.md) — Returns a directory enumerator object that can be used to perform a deep enumeration of the directory at the specified URL.
- [`enumerator(atPath:)`](enumerator(atpath_)~4044b3.md) — Returns a directory enumerator object that can be used to perform a deep enumeration of the directory at the specified path.
- [`FileManager.DirectoryEnumerator`](directoryenumerator.md) — An object that enumerates the contents of a directory.
- [`mountedVolumeURLs(includingResourceValuesForKeys:options:)`](mountedvolumeurls(includingresourcevaluesforkeys_options_)~830c96.md) — Returns an array of URLs that identify the mounted volumes available on the device.
- [`FileManager.VolumeEnumerationOptions`](volumeenumerationoptions.md) — Options for enumerating mounted volumes with the [`mountedVolumeURLs(includingResourceValuesForKeys:options:)`](mountedvolumeurls(includingresourcevaluesforkeys_options_)~830c96.md) method.
- [`subpaths(atPath:)`](subpaths(atpath_)~cad2cf.md) — Returns an array of strings identifying the paths for all items in the specified directory.
