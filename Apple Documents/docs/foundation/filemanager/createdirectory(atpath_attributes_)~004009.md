---
title: "createDirectory(atPath:attributes:)"
path: /documentation/foundation/filemanager/createdirectory(atpath:attributes:)
url: https://developer.apple.com/documentation/foundation/filemanager/createdirectory(atpath:attributes:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# createDirectory(atPath:attributes:)

*Instance Method*

Creates a directory (without contents) at a given path with given attributes.

**Availability:** iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func createDirectory(atPath path: String, attributes: [AnyHashable : Any] = [:]) -> Bool
```

## Parameters

- `path`: The path at which to create the new directory. The directory to be created must not yet exist, but its parent directory must exist.
- `attributes`: The file attributes for the new directory. The attributes you can set are owner and group numbers, file permissions, and modification date. If you specify `nil` for `attributes`, default values for these attributes are set (particularly write access for the creator and read access for others). For a list of keys you can include in this dictionary, Supporting Types. Some of the keys, such as `NSFileHFSCreatorCode` and `NSFileHFSTypeCode`, do not apply to directories.

## Return Value

[`true`](../../swift/true.md) if the operation was successful, otherwise [`false`](../../swift/false.md).

## Discussion

Because this method does not return error information, it has been deprecated as of OS X v10.5. Use [`createDirectory(atPath:withIntermediateDirectories:attributes:)`](createdirectory(atpath_withintermediatedirectories_attributes_)~6f2a56.md) instead.

## See Also

### Related Documentation

- [`changeCurrentDirectoryPath(_:)`](changecurrentdirectorypath(__)~874f8d.md) — Changes the path of the current working directory to the specified path.
- [`createDirectory(atPath:withIntermediateDirectories:attributes:)`](createdirectory(atpath_withintermediatedirectories_attributes_)~6f2a56.md) — Creates a directory with given attributes at the specified path.
- [`createFile(atPath:contents:attributes:)`](createfile(atpath_contents_attributes_)~51eff2.md) — Creates a file with the specified content and attributes at the given location.
- [`setAttributes(_:ofItemAtPath:)`](setattributes(__ofitematpath_)~eb052f.md) — Sets the attributes of the specified file or directory.
- [`currentDirectoryPath`](currentdirectorypath.md) — The path to the program’s current directory.

### Deprecated Methods

- [`changeFileAttributes(_:atPath:)`](changefileattributes(__atpath_)~af01ca.md) — Changes the attributes of a given file or directory. *(deprecated)*
- [`fileAttributes(atPath:traverseLink:)`](fileattributes(atpath_traverselink_)~590d1c.md) — Returns a dictionary that describes the POSIX attributes of the file specified at a given. *(deprecated)*
- [`fileSystemAttributes(atPath:)`](filesystemattributes(atpath_)~fa6a52.md) — Returns a dictionary that describes the attributes of the mounted file system on which a given path resides. *(deprecated)*
- [`directoryContents(atPath:)`](directorycontents(atpath_)~0b81ba.md) — Returns the directories and files (including symbolic links) contained in a given directory. *(deprecated)*
- [`createSymbolicLink(atPath:pathContent:)`](createsymboliclink(atpath_pathcontent_)~a66710.md) — Creates a symbolic link identified by a given path that refers to a given location. *(deprecated)*
- [`pathContentOfSymbolicLink(atPath:)`](pathcontentofsymboliclink(atpath_)~d5eb5c.md) — Returns the path of the directory or file that a symbolic link at a given path refers to. *(deprecated)*
- [`fileManager(_:shouldProceedAfterError:)`](../../objectivec/nsobject-swift.class/filemanager(__shouldproceedaftererror_)~d78daa.md) — An `NSFileManager` object sends this message to its handler for each error it encounters when copying, moving, removing, or linking files or directories. *(deprecated)*
- [`fileManager(_:willProcessPath:)`](../../objectivec/nsobject-swift.class/filemanager(__willprocesspath_)~4d21a0.md) — An `NSFileManager` object sends this message to a handler immediately before attempting to move, copy, rename, or delete, or before attempting to link to a given path. *(deprecated)*
- [`replaceItemAtURL(originalItemURL:withItemAtURL:backupItemName:options:)`](replaceitematurl(originalitemurl_withitematurl_backupitemname_options_)~999647.md) — Replaces the contents of the item at the specified URL in a manner that ensures no data loss occurs. *(deprecated)*
