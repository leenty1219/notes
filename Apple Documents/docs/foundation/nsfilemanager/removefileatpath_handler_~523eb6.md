---
title: "removeFileAtPath:handler:"
path: /documentation/foundation/nsfilemanager/removefileatpath:handler:
url: https://developer.apple.com/documentation/foundation/nsfilemanager/removefileatpath:handler:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.5)"
---

# removeFileAtPath:handler:

*Instance Method*

Deletes the file, link, or directory (including, recursively, all subdirectories, files, and links in the directory) identified by a given path.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.5)

```occ
- (BOOL) removeFileAtPath:(NSString *) path handler:(id) handler;
```

## Parameters

- `path`: The path of a file, link, or directory to delete. The value must not be “`.`” or “`..`”.
- `handler`: An object that responds to the callback messages [`fileManager(_:willProcessPath:)`](../../objectivec/nsobject-swift.class/filemanager(__willprocesspath_)~4d21a0.md) and [`fileManager(_:shouldProceedAfterError:)`](../../objectivec/nsobject-swift.class/filemanager(__shouldproceedaftererror_)~d78daa.md). You can specify `nil` for `handler`; if you do so and an error occurs, the deletion stops and the method automatically returns [`false`](../../swift/false.md).

## Return Value

[`true`](../../swift/true.md) if the removal operation is successful. If the operation is not successful, but the handler method [`fileManager(_:shouldProceedAfterError:)`](../../objectivec/nsobject-swift.class/filemanager(__shouldproceedaftererror_)~d78daa.md) returns [`true`](../../swift/true.md), also returns [`true`](../../swift/true.md); otherwise returns [`false`](../../swift/false.md).

## Discussion

This callback mechanism provided by `handler` is similar to delegation. `NSFileManager` sends [`fileManager(_:willProcessPath:)`](../../objectivec/nsobject-swift.class/filemanager(__willprocesspath_)~4d21a0.md) when it begins a copy, move, remove, or link operation. It sends [`fileManager(_:shouldProceedAfterError:)`](../../objectivec/nsobject-swift.class/filemanager(__shouldproceedaftererror_)~d78daa.md) when it encounters any error in processing.

Since the removal of directory contents is so thorough and final, be careful when using this method. If you specify “`.`” or “`..`” for `path` an `NSInvalidArgumentException` exception is raised. This method does not traverse symbolic links.

### Special Considerations

Because this method does not return error information, it has been deprecated as of OS X v10.5. Use [`removeItem(at:)`](../filemanager/removeitem(at_)~0838bf.md) instead.

## See Also

### Related Documentation

- [`linkItem(at:to:)`](../filemanager/linkitem(at_to_)~36f196.md) — Creates a hard link between the items at the specified URLs.
- [`moveItem(atPath:toPath:)`](../filemanager/moveitem(atpath_topath_)~436591.md) — Moves the file or directory at the specified path to a new location synchronously.
- [`copyItem(atPath:toPath:)`](../filemanager/copyitem(atpath_topath_)~9685e9.md) — Copies the item at the specified path to a new location synchronously.
- [`removeItem(atPath:)`](../filemanager/removeitem(atpath_)~f71643.md) — Removes the file or directory at the specified path.

### Deprecated Methods

- [`copyPath:toPath:handler:`](copypath_topath_handler_~eda179.md) — Copies the directory or file specified in a given path to a different location in the file system identified by another path. *(deprecated)*
- [`movePath:toPath:handler:`](movepath_topath_handler_~59761f.md) — Moves the directory or file specified by a given path to a different location in the file system identified by another path. *(deprecated)*
- [`changeFileAttributes(_:atPath:)`](../filemanager/changefileattributes(__atpath_)~af01ca.md) — Changes the attributes of a given file or directory. *(deprecated)*
- [`fileAttributes(atPath:traverseLink:)`](../filemanager/fileattributes(atpath_traverselink_)~590d1c.md) — Returns a dictionary that describes the POSIX attributes of the file specified at a given. *(deprecated)*
- [`fileSystemAttributes(atPath:)`](../filemanager/filesystemattributes(atpath_)~fa6a52.md) — Returns a dictionary that describes the attributes of the mounted file system on which a given path resides. *(deprecated)*
- [`directoryContents(atPath:)`](../filemanager/directorycontents(atpath_)~0b81ba.md) — Returns the directories and files (including symbolic links) contained in a given directory. *(deprecated)*
- [`createDirectory(atPath:attributes:)`](../filemanager/createdirectory(atpath_attributes_)~004009.md) — Creates a directory (without contents) at a given path with given attributes. *(deprecated)*
- [`createSymbolicLink(atPath:pathContent:)`](../filemanager/createsymboliclink(atpath_pathcontent_)~a66710.md) — Creates a symbolic link identified by a given path that refers to a given location. *(deprecated)*
- [`pathContentOfSymbolicLink(atPath:)`](../filemanager/pathcontentofsymboliclink(atpath_)~d5eb5c.md) — Returns the path of the directory or file that a symbolic link at a given path refers to. *(deprecated)*
- [`linkPath:toPath:handler:`](linkpath_topath_handler_~94fe46.md) — Creates a link from a source to a destination. *(deprecated)*
- [`fileManager(_:shouldProceedAfterError:)`](../../objectivec/nsobject-swift.class/filemanager(__shouldproceedaftererror_)~d78daa.md) — An `NSFileManager` object sends this message to its handler for each error it encounters when copying, moving, removing, or linking files or directories. *(deprecated)*
- [`fileManager(_:willProcessPath:)`](../../objectivec/nsobject-swift.class/filemanager(__willprocesspath_)~4d21a0.md) — An `NSFileManager` object sends this message to a handler immediately before attempting to move, copy, rename, or delete, or before attempting to link to a given path. *(deprecated)*
