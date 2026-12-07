---
title: "contentsOfDirectory(atPath:)"
path: /documentation/foundation/filemanager/contentsofdirectory(atpath:)
url: https://developer.apple.com/documentation/foundation/filemanager/contentsofdirectory(atpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# contentsOfDirectory(atPath:)

*Instance Method*

Performs a shallow search of the specified directory and returns the paths of any contained items.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func contentsOfDirectory(atPath path: String) throws -> [String]
```

## Parameters

- `path`: The path to the directory whose contents you want to enumerate.

## Return Value

An array of [`NSString`](../nsstring.md) objects, each of which identifies a file, directory, or symbolic link contained in `path`. Returns an empty array if the directory exists but has no contents. In Objective-C, if an error occurs, this method returns `nil` and assigns an appropriate error object to the `error` parameter.

## Discussion

This method performs a shallow search of the directory and therefore does not traverse symbolic links or return the contents of any subdirectories. This method also does not return URLs for the current directory (”`.`”), parent directory (”`..`”), or resource forks (files that begin with “`._`”) but it does return other hidden files (files that begin with a period character). If you need to perform a deep enumeration, use the [`enumeratorAtURL:includingPropertiesForKeys:options:errorHandler:`](../nsfilemanager/enumeratoraturl_includingpropertiesforkeys_options_errorhandler_~3b4240.md) method instead.

The order of the files in the returned array is undefined.

> **Handling Errors in Swift**
>
>  In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Related Documentation

- [`fileExists(atPath:isDirectory:)`](fileexists(atpath_isdirectory_)~c9e3e1.md) — Returns a Boolean value that indicates whether a file or directory exists at a specified path.
- [`currentDirectoryPath`](currentdirectorypath.md) — The path to the program’s current directory.

### Discovering directory contents

- [`contentsOfDirectory(at:includingPropertiesForKeys:options:)`](contentsofdirectory(at_includingpropertiesforkeys_options_)~4ccfb3.md) — Performs a shallow search of the specified directory and returns URLs for the contained items.
- [`enumerator(at:includingPropertiesForKeys:options:errorHandler:)`](enumerator(at_includingpropertiesforkeys_options_errorhandler_)~0abbd0.md) — Returns a directory enumerator object that can be used to perform a deep enumeration of the directory at the specified URL.
- [`enumerator(atPath:)`](enumerator(atpath_)~4044b3.md) — Returns a directory enumerator object that can be used to perform a deep enumeration of the directory at the specified path.
- [`FileManager.DirectoryEnumerator`](directoryenumerator.md) — An object that enumerates the contents of a directory.
- [`mountedVolumeURLs(includingResourceValuesForKeys:options:)`](mountedvolumeurls(includingresourcevaluesforkeys_options_)~830c96.md) — Returns an array of URLs that identify the mounted volumes available on the device.
- [`FileManager.VolumeEnumerationOptions`](volumeenumerationoptions.md) — Options for enumerating mounted volumes with the [`mountedVolumeURLs(includingResourceValuesForKeys:options:)`](mountedvolumeurls(includingresourcevaluesforkeys_options_)~830c96.md) method.
- [`subpathsOfDirectory(atPath:)`](subpathsofdirectory(atpath_)~835e75.md) — Performs a deep enumeration of the specified directory and returns the paths of all of the contained subdirectories.
- [`subpaths(atPath:)`](subpaths(atpath_)~cad2cf.md) — Returns an array of strings identifying the paths for all items in the specified directory.
