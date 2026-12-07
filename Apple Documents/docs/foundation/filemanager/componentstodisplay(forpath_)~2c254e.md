---
title: "componentsToDisplay(forPath:)"
path: /documentation/foundation/filemanager/componentstodisplay(forpath:)
url: https://developer.apple.com/documentation/foundation/filemanager/componentstodisplay(forpath:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# componentsToDisplay(forPath:)

*Instance Method*

Returns an array of strings representing the user-visible components of a given path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func componentsToDisplay(forPath path: String) -> [String]?
```

## Parameters

- `path`: A pathname.

## Return Value

An array of [`NSString`](../nsstring.md) objects representing the user-visible (for the Finder, Open and Save panels, and so on) components of `path`. Returns `nil` if path does not exist.

## Discussion

These components cannot be used for path operations and are only suitable for display to the user.

## See Also

### Getting and setting attributes

- [`displayName(atPath:)`](displayname(atpath_)~ecc4fe.md) — Returns the display name of the file or directory at a specified path.
- [`attributesOfItem(atPath:)`](attributesofitem(atpath_)~9cff63.md) — Returns the attributes of the item at a given path.
- [`attributesOfFileSystem(forPath:)`](attributesoffilesystem(forpath_)~1ad962.md) — Returns a dictionary that describes the attributes of the mounted file system on which a given path resides.
- [`setAttributes(_:ofItemAtPath:)`](setattributes(__ofitematpath_)~eb052f.md) — Sets the attributes of the specified file or directory.
