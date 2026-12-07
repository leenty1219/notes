---
title: "fileSystemAttributes(atPath:)"
path: /documentation/foundation/filemanager/filesystemattributes(atpath:)
url: https://developer.apple.com/documentation/foundation/filemanager/filesystemattributes(atpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# fileSystemAttributes(atPath:)

*Instance Method*

Returns a dictionary that describes the attributes of the mounted file system on which a given path resides.

**Availability:** iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func fileSystemAttributes(atPath path: String) -> [AnyHashable : Any]?
```

## Parameters

- `path`: Any pathname within the mounted file system.

## Return Value

An `NSDictionary` object that describes the attributes of the mounted file system on which `path` resides. See `File-System Attribute Keys` for a description of the keys available in the dictionary.

## Discussion

Because this method does not return error information, it has been deprecated as of OS X v10.5. Use [`attributesOfFileSystem(forPath:)`](attributesoffilesystem(forpath_)~1ad962.md) instead.

## See Also

### Related Documentation

- [`attributesOfItem(atPath:)`](attributesofitem(atpath_)~9cff63.md) — Returns the attributes of the item at a given path.
- [`attributesOfFileSystem(forPath:)`](attributesoffilesystem(forpath_)~1ad962.md) — Returns a dictionary that describes the attributes of the mounted file system on which a given path resides.
- [`setAttributes(_:ofItemAtPath:)`](setattributes(__ofitematpath_)~eb052f.md) — Sets the attributes of the specified file or directory.

### Deprecated Methods

- [`changeFileAttributes(_:atPath:)`](changefileattributes(__atpath_)~af01ca.md) — Changes the attributes of a given file or directory. *(deprecated)*
- [`fileAttributes(atPath:traverseLink:)`](fileattributes(atpath_traverselink_)~590d1c.md) — Returns a dictionary that describes the POSIX attributes of the file specified at a given. *(deprecated)*
- [`directoryContents(atPath:)`](directorycontents(atpath_)~0b81ba.md) — Returns the directories and files (including symbolic links) contained in a given directory. *(deprecated)*
- [`createDirectory(atPath:attributes:)`](createdirectory(atpath_attributes_)~004009.md) — Creates a directory (without contents) at a given path with given attributes. *(deprecated)*
- [`createSymbolicLink(atPath:pathContent:)`](createsymboliclink(atpath_pathcontent_)~a66710.md) — Creates a symbolic link identified by a given path that refers to a given location. *(deprecated)*
- [`pathContentOfSymbolicLink(atPath:)`](pathcontentofsymboliclink(atpath_)~d5eb5c.md) — Returns the path of the directory or file that a symbolic link at a given path refers to. *(deprecated)*
- [`fileManager(_:shouldProceedAfterError:)`](../../objectivec/nsobject-swift.class/filemanager(__shouldproceedaftererror_)~d78daa.md) — An `NSFileManager` object sends this message to its handler for each error it encounters when copying, moving, removing, or linking files or directories. *(deprecated)*
- [`fileManager(_:willProcessPath:)`](../../objectivec/nsobject-swift.class/filemanager(__willprocesspath_)~4d21a0.md) — An `NSFileManager` object sends this message to a handler immediately before attempting to move, copy, rename, or delete, or before attempting to link to a given path. *(deprecated)*
- [`replaceItemAtURL(originalItemURL:withItemAtURL:backupItemName:options:)`](replaceitematurl(originalitemurl_withitematurl_backupitemname_options_)~999647.md) — Replaces the contents of the item at the specified URL in a manner that ensures no data loss occurs. *(deprecated)*
