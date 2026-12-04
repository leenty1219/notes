---
title: "createSymbolicLink(atPath:pathContent:)"
path: /documentation/foundation/filemanager/createsymboliclink(atpath:pathcontent:)
url: https://developer.apple.com/documentation/foundation/filemanager/createsymboliclink(atpath:pathcontent:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# createSymbolicLink(atPath:pathContent:)

*Instance Method*

Creates a symbolic link identified by a given path that refers to a given location.

**Availability:** iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func createSymbolicLink(atPath path: String, pathContent otherpath: String) -> Bool
```

## Parameters

- `path`: The path for a symbolic link.
- `otherpath`: The path to which `path` should refer.

## Return Value

[`true`](../../swift/true.md) if the operation is successful, otherwise [`false`](../../swift/false.md). Returns [`false`](../../swift/false.md) if a file, directory, or symbolic link identical to `path` already exists.

## Discussion

Creates a symbolic link identified by `path` that refers to the location `otherPath` in the file system.

### Special Considerations

Because this method does not return error information, it has been deprecated as of OS X v10.5. Use [`createSymbolicLink(atPath:withDestinationPath:)`](createsymboliclink(atpath_withdestinationpath_)~264c1d.md) instead.

## See Also

### Related Documentation

- [`removeItem(atPath:)`](removeitem(atpath_)~f71643.md) — Removes the file or directory at the specified path.
- [`destinationOfSymbolicLink(atPath:)`](destinationofsymboliclink(atpath_)~a5e734.md) — Returns the path of the item pointed to by a symbolic link.
- [`createSymbolicLink(atPath:withDestinationPath:)`](createsymboliclink(atpath_withdestinationpath_)~264c1d.md) — Creates a symbolic link that points to the specified destination.

### Deprecated Methods

- [`changeFileAttributes(_:atPath:)`](changefileattributes(__atpath_)~af01ca.md) — Changes the attributes of a given file or directory. *(deprecated)*
- [`fileAttributes(atPath:traverseLink:)`](fileattributes(atpath_traverselink_)~590d1c.md) — Returns a dictionary that describes the POSIX attributes of the file specified at a given. *(deprecated)*
- [`fileSystemAttributes(atPath:)`](filesystemattributes(atpath_)~fa6a52.md) — Returns a dictionary that describes the attributes of the mounted file system on which a given path resides. *(deprecated)*
- [`directoryContents(atPath:)`](directorycontents(atpath_)~0b81ba.md) — Returns the directories and files (including symbolic links) contained in a given directory. *(deprecated)*
- [`createDirectory(atPath:attributes:)`](createdirectory(atpath_attributes_)~004009.md) — Creates a directory (without contents) at a given path with given attributes. *(deprecated)*
- [`pathContentOfSymbolicLink(atPath:)`](pathcontentofsymboliclink(atpath_)~d5eb5c.md) — Returns the path of the directory or file that a symbolic link at a given path refers to. *(deprecated)*
- [`fileManager(_:shouldProceedAfterError:)`](../../objectivec/nsobject-swift.class/filemanager(__shouldproceedaftererror_)~d78daa.md) — An `NSFileManager` object sends this message to its handler for each error it encounters when copying, moving, removing, or linking files or directories. *(deprecated)*
- [`fileManager(_:willProcessPath:)`](../../objectivec/nsobject-swift.class/filemanager(__willprocesspath_)~4d21a0.md) — An `NSFileManager` object sends this message to a handler immediately before attempting to move, copy, rename, or delete, or before attempting to link to a given path. *(deprecated)*
- [`replaceItemAtURL(originalItemURL:withItemAtURL:backupItemName:options:)`](replaceitematurl(originalitemurl_withitematurl_backupitemname_options_)~999647.md) — Replaces the contents of the item at the specified URL in a manner that ensures no data loss occurs. *(deprecated)*
