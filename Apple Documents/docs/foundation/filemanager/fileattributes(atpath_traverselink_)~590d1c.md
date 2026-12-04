---
title: "fileAttributes(atPath:traverseLink:)"
path: /documentation/foundation/filemanager/fileattributes(atpath:traverselink:)
url: https://developer.apple.com/documentation/foundation/filemanager/fileattributes(atpath:traverselink:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# fileAttributes(atPath:traverseLink:)

*Instance Method*

Returns a dictionary that describes the POSIX attributes of the file specified at a given.

**Availability:** iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func fileAttributes(atPath path: String, traverseLink yorn: Bool) -> [AnyHashable : Any]?
```

## Parameters

- `path`: A file path.
- `yorn`: If `path` is not a symbolic link, this parameter has no effect. If `path` is a symbolic link, then:

  - If [`true`](../../swift/true.md) the attributes of the linked-to file are returned, or if the link points to a nonexistent file the method returns `nil`.
- If [`false`](../../swift/false.md), the attributes of the symbolic link are returned.

## Return Value

An `NSDictionary` object that describes the POSIX attributes of the file specified at `path`. The keys in the dictionary are described in `File Attribute Keys`. If there is no item at `path`, returns `nil`.

## Discussion

This code example gets several attributes of a file and logs them.

```objc
NSFileManager *fileManager = [[NSFileManager alloc] init];
NSString *path = @"/tmp/List";
NSDictionary *fileAttributes = [fileManager fileAttributesAtPath:path traverseLink:YES];
 
if (fileAttributes != nil) {
    NSNumber *fileSize;
    NSString *fileOwner;
    NSDate *fileModDate;
    if (fileSize = [fileAttributes objectForKey:NSFileSize]) {
        NSLog(@"File size: %qi\n", [fileSize unsignedLongLongValue]);
    }
    if (fileOwner = [fileAttributes objectForKey:NSFileOwnerAccountName]) {
        NSLog(@"Owner: %@\n", fileOwner);
    }
    if (fileModDate = [fileAttributes objectForKey:NSFileModificationDate]) {
        NSLog(@"Modification date: %@\n", fileModDate);
    }
}
else {
    NSLog(@"Path (%@) is invalid.", path);
}
```

As a convenience, `NSDictionary` provides a set of methods (declared as a category in `NSFileManager.h`) for quickly and efficiently obtaining attribute information from the returned dictionary: [`fileGroupOwnerAccountName()`](../nsdictionary/filegroupowneraccountname().md), [`fileModificationDate()`](../nsdictionary/filemodificationdate().md), [`fileOwnerAccountName()`](../nsdictionary/fileowneraccountname().md), [`filePosixPermissions()`](../nsdictionary/fileposixpermissions().md), [`fileSize()`](../nsdictionary/filesize().md), [`fileSystemFileNumber()`](../nsdictionary/filesystemfilenumber().md), [`fileSystemNumber()`](../nsdictionary/filesystemnumber().md), and [`fileType()`](../nsdictionary/filetype().md). For example, you could rewrite the file modification statement in the code example above as:

```objc
if (fileModDate = [fileAttributes fileModificationDate])
    NSLog(@"Modification date: %@\n", fileModDate);
```

### Special Considerations

Because this method does not return error information, it has been deprecated as of OS X v10.5. Use [`attributesOfItem(atPath:)`](attributesofitem(atpath_)~9cff63.md) instead.

## See Also

### Related Documentation

- [`attributesOfItem(atPath:)`](attributesofitem(atpath_)~9cff63.md) — Returns the attributes of the item at a given path.
- [`setAttributes(_:ofItemAtPath:)`](setattributes(__ofitematpath_)~eb052f.md) — Sets the attributes of the specified file or directory.

### Deprecated Methods

- [`changeFileAttributes(_:atPath:)`](changefileattributes(__atpath_)~af01ca.md) — Changes the attributes of a given file or directory. *(deprecated)*
- [`fileSystemAttributes(atPath:)`](filesystemattributes(atpath_)~fa6a52.md) — Returns a dictionary that describes the attributes of the mounted file system on which a given path resides. *(deprecated)*
- [`directoryContents(atPath:)`](directorycontents(atpath_)~0b81ba.md) — Returns the directories and files (including symbolic links) contained in a given directory. *(deprecated)*
- [`createDirectory(atPath:attributes:)`](createdirectory(atpath_attributes_)~004009.md) — Creates a directory (without contents) at a given path with given attributes. *(deprecated)*
- [`createSymbolicLink(atPath:pathContent:)`](createsymboliclink(atpath_pathcontent_)~a66710.md) — Creates a symbolic link identified by a given path that refers to a given location. *(deprecated)*
- [`pathContentOfSymbolicLink(atPath:)`](pathcontentofsymboliclink(atpath_)~d5eb5c.md) — Returns the path of the directory or file that a symbolic link at a given path refers to. *(deprecated)*
- [`fileManager(_:shouldProceedAfterError:)`](../../objectivec/nsobject-swift.class/filemanager(__shouldproceedaftererror_)~d78daa.md) — An `NSFileManager` object sends this message to its handler for each error it encounters when copying, moving, removing, or linking files or directories. *(deprecated)*
- [`fileManager(_:willProcessPath:)`](../../objectivec/nsobject-swift.class/filemanager(__willprocesspath_)~4d21a0.md) — An `NSFileManager` object sends this message to a handler immediately before attempting to move, copy, rename, or delete, or before attempting to link to a given path. *(deprecated)*
- [`replaceItemAtURL(originalItemURL:withItemAtURL:backupItemName:options:)`](replaceitematurl(originalitemurl_withitematurl_backupitemname_options_)~999647.md) — Replaces the contents of the item at the specified URL in a manner that ensures no data loss occurs. *(deprecated)*
