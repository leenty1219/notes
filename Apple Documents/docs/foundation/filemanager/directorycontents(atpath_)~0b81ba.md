---
title: "directoryContents(atPath:)"
path: /documentation/foundation/filemanager/directorycontents(atpath:)
url: https://developer.apple.com/documentation/foundation/filemanager/directorycontents(atpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# directoryContents(atPath:)

*Instance Method*

Returns the directories and files (including symbolic links) contained in a given directory.

**Availability:** iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func directoryContents(atPath path: String) -> [Any]?
```

## Parameters

- `path`: A path to a directory.

## Return Value

An array of [`NSString`](../nsstring.md) objects identifying the directories and files (including symbolic links) contained in `path`. Returns an empty array if the directory exists but has no contents. Returns `nil` if the directory specified at `path` does not exist or there is some other error accessing it.

## Discussion

The search is shallow, and therefore does not return the contents of any subdirectories and does not traverse symbolic links in the specified directory. This returned array does not contain strings for the current directory (”`.`”), parent directory (”`..`”), or resource forks (begin with “._”).

### Special Considerations

Because this method does not return error information, it has been deprecated as of OS X v10.5. Use [`contentsOfDirectory(atPath:)`](contentsofdirectory(atpath_)~e631cc.md) instead.

## See Also

### Related Documentation

- [`currentDirectoryPath`](currentdirectorypath.md) — The path to the program’s current directory.
- [`fileExists(atPath:isDirectory:)`](fileexists(atpath_isdirectory_)~c9e3e1.md) — Returns a Boolean value that indicates whether a file or directory exists at a specified path.
- [`subpaths(atPath:)`](subpaths(atpath_)~cad2cf.md) — Returns an array of strings identifying the paths for all items in the specified directory.
- [`contentsOfDirectory(atPath:)`](contentsofdirectory(atpath_)~e631cc.md) — Performs a shallow search of the specified directory and returns the paths of any contained items.
- [`enumerator(atPath:)`](enumerator(atpath_)~4044b3.md) — Returns a directory enumerator object that can be used to perform a deep enumeration of the directory at the specified path.

### Deprecated Methods

- [`changeFileAttributes(_:atPath:)`](changefileattributes(__atpath_)~af01ca.md) — Changes the attributes of a given file or directory. *(deprecated)*
- [`fileAttributes(atPath:traverseLink:)`](fileattributes(atpath_traverselink_)~590d1c.md) — Returns a dictionary that describes the POSIX attributes of the file specified at a given. *(deprecated)*
- [`fileSystemAttributes(atPath:)`](filesystemattributes(atpath_)~fa6a52.md) — Returns a dictionary that describes the attributes of the mounted file system on which a given path resides. *(deprecated)*
- [`createDirectory(atPath:attributes:)`](createdirectory(atpath_attributes_)~004009.md) — Creates a directory (without contents) at a given path with given attributes. *(deprecated)*
- [`createSymbolicLink(atPath:pathContent:)`](createsymboliclink(atpath_pathcontent_)~a66710.md) — Creates a symbolic link identified by a given path that refers to a given location. *(deprecated)*
- [`pathContentOfSymbolicLink(atPath:)`](pathcontentofsymboliclink(atpath_)~d5eb5c.md) — Returns the path of the directory or file that a symbolic link at a given path refers to. *(deprecated)*
- [`fileManager(_:shouldProceedAfterError:)`](../../objectivec/nsobject-swift.class/filemanager(__shouldproceedaftererror_)~d78daa.md) — An `NSFileManager` object sends this message to its handler for each error it encounters when copying, moving, removing, or linking files or directories. *(deprecated)*
- [`fileManager(_:willProcessPath:)`](../../objectivec/nsobject-swift.class/filemanager(__willprocesspath_)~4d21a0.md) — An `NSFileManager` object sends this message to a handler immediately before attempting to move, copy, rename, or delete, or before attempting to link to a given path. *(deprecated)*
- [`replaceItemAtURL(originalItemURL:withItemAtURL:backupItemName:options:)`](replaceitematurl(originalitemurl_withitematurl_backupitemname_options_)~999647.md) — Replaces the contents of the item at the specified URL in a manner that ensures no data loss occurs. *(deprecated)*
