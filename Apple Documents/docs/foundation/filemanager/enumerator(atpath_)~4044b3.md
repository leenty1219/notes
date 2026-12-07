---
title: "enumerator(atPath:)"
path: /documentation/foundation/filemanager/enumerator(atpath:)
url: https://developer.apple.com/documentation/foundation/filemanager/enumerator(atpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# enumerator(atPath:)

*Instance Method*

Returns a directory enumerator object that can be used to perform a deep enumeration of the directory at the specified path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func enumerator(atPath path: String) -> FileManager.DirectoryEnumerator?
```

## Parameters

- `path`: The path of the directory to enumerate.

## Return Value

A [`FileManager.DirectoryEnumerator`](directoryenumerator.md) object that enumerates the contents of the directory at `path`.

## Discussion

If `path` is a filename, the method returns an enumerator object that enumerates no files—the first call to [`nextObject()`](../nsenumerator/nextobject().md) will return `nil`.

Because the enumeration is deep—that is, it lists the contents of all subdirectories—this enumerator object is useful for performing actions that involve large file-system subtrees. This method does not resolve symbolic links encountered in the traversal process, nor does it recurse through them if they point to a directory.

This code fragment enumerates the subdirectories and files under a user’s `Documents` directory and processes all files with an extension of `.doc`:

```objc
NSString *docsDir = [NSHomeDirectory() stringByAppendingPathComponent:  @"Documents"];
NSFileManager *localFileManager=[[NSFileManager alloc] init];
NSDirectoryEnumerator *dirEnum =
    [localFileManager enumeratorAtPath:docsDir];
 
NSString *file;
while ((file = [dirEnum nextObject])) {
    if ([[file pathExtension] isEqualToString: @"doc"]) {
        // process the document
        [self scanDocument: [docsDir stringByAppendingPathComponent:file]];
    }
}
```

The [`FileManager.DirectoryEnumerator`](directoryenumerator.md) class has methods for obtaining the attributes of the existing path and of the parent directory and for skipping descendants of the existing path.

## See Also

### Related Documentation

- [`attributesOfItem(atPath:)`](attributesofitem(atpath_)~9cff63.md) — Returns the attributes of the item at a given path.
- [`currentDirectoryPath`](currentdirectorypath.md) — The path to the program’s current directory.

### Discovering directory contents

- [`contentsOfDirectory(at:includingPropertiesForKeys:options:)`](contentsofdirectory(at_includingpropertiesforkeys_options_)~4ccfb3.md) — Performs a shallow search of the specified directory and returns URLs for the contained items.
- [`contentsOfDirectory(atPath:)`](contentsofdirectory(atpath_)~e631cc.md) — Performs a shallow search of the specified directory and returns the paths of any contained items.
- [`enumerator(at:includingPropertiesForKeys:options:errorHandler:)`](enumerator(at_includingpropertiesforkeys_options_errorhandler_)~0abbd0.md) — Returns a directory enumerator object that can be used to perform a deep enumeration of the directory at the specified URL.
- [`FileManager.DirectoryEnumerator`](directoryenumerator.md) — An object that enumerates the contents of a directory.
- [`mountedVolumeURLs(includingResourceValuesForKeys:options:)`](mountedvolumeurls(includingresourcevaluesforkeys_options_)~830c96.md) — Returns an array of URLs that identify the mounted volumes available on the device.
- [`FileManager.VolumeEnumerationOptions`](volumeenumerationoptions.md) — Options for enumerating mounted volumes with the [`mountedVolumeURLs(includingResourceValuesForKeys:options:)`](mountedvolumeurls(includingresourcevaluesforkeys_options_)~830c96.md) method.
- [`subpathsOfDirectory(atPath:)`](subpathsofdirectory(atpath_)~835e75.md) — Performs a deep enumeration of the specified directory and returns the paths of all of the contained subdirectories.
- [`subpaths(atPath:)`](subpaths(atpath_)~cad2cf.md) — Returns an array of strings identifying the paths for all items in the specified directory.
