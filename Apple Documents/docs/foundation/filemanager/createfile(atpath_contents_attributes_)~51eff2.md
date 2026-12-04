---
title: "createFile(atPath:contents:attributes:)"
path: /documentation/foundation/filemanager/createfile(atpath:contents:attributes:)
url: https://developer.apple.com/documentation/foundation/filemanager/createfile(atpath:contents:attributes:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# createFile(atPath:contents:attributes:)

*Instance Method*

Creates a file with the specified content and attributes at the given location.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func createFile(atPath path: String, contents data: Data?, attributes attr: [FileAttributeKey : Any]? = nil) -> Bool
```

## Parameters

- `path`: The path for the new file.
- `data`: A data object containing the contents of the new file.
- `attr`: A dictionary containing the attributes to associate with the new file. You can use these attributes to set the owner and group numbers, file permissions, and modification date. For a list of keys, see [`FileAttributeKey`](../fileattributekey.md). If you specify `nil` for `attributes`, the file is created with a set of default attributes.

## Return Value

[`true`](../../swift/true.md) if the operation was successful or if the item already exists, otherwise [`false`](../../swift/false.md).

## Discussion

If you specify `nil` for the `attributes` parameter, this method uses a default set of values for the owner, group, and permissions of any newly created directories in the path. Similarly, if you omit a specific attribute, the default value is used. The default values for newly created files are as follows:

- Permissions are set according to the umask of the current process. For more information, see umask.
- The owner ID is set to the effective user ID of the process.
- The group ID is set to that of the parent directory.

If a file already exists at `path`, this method overwrites the contents of that file if the current process has the appropriate privileges to do so.

## See Also

### Related Documentation

- [`attributesOfItem(atPath:)`](attributesofitem(atpath_)~9cff63.md) — Returns the attributes of the item at a given path.
- [`contents(atPath:)`](contents(atpath_)~5def92.md) — Returns the contents of the file at the specified path.
- [`setAttributes(_:ofItemAtPath:)`](setattributes(__ofitematpath_)~eb052f.md) — Sets the attributes of the specified file or directory.
- [`FileAttributeKey`](../fileattributekey.md) — Keys in dictionaries used to get and set file attributes.

### Creating and deleting items

- [`createDirectory(at:withIntermediateDirectories:attributes:)`](createdirectory(at_withintermediatedirectories_attributes_)~7f580d.md) — Creates a directory with the given attributes at the specified URL.
- [`createDirectory(atPath:withIntermediateDirectories:attributes:)`](createdirectory(atpath_withintermediatedirectories_attributes_)~6f2a56.md) — Creates a directory with given attributes at the specified path.
- [`removeItem(at:)`](removeitem(at_)~0838bf.md) — Removes the file or directory at the specified URL.
- [`removeItem(atPath:)`](removeitem(atpath_)~f71643.md) — Removes the file or directory at the specified path.
- [`trashItem(at:resultingItemURL:)`](trashitem(at_resultingitemurl_)~9760f3.md) — Moves an item to the trash.
