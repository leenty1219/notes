---
title: "mountedVolumeURLs(includingResourceValuesForKeys:options:)"
path: /documentation/foundation/filemanager/mountedvolumeurls(includingresourcevaluesforkeys:options:)
url: https://developer.apple.com/documentation/foundation/filemanager/mountedvolumeurls(includingresourcevaluesforkeys:options:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# mountedVolumeURLs(includingResourceValuesForKeys:options:)

*Instance Method*

Returns an array of URLs that identify the mounted volumes available on the device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func mountedVolumeURLs(includingResourceValuesForKeys propertyKeys: [URLResourceKey]?, options: FileManager.VolumeEnumerationOptions = []) -> [URL]?
```

## Parameters

- `propertyKeys`: An array of keys that identify the file properties that you want pre-fetched for each volume. For each returned URL, the values for these keys are cached in the corresponding [`NSURL`](../nsurl.md) objects. You may specify `nil` for this parameter. For a list of keys you can specify, see Common File System Resource Keys.
- `options`: Option flags for the enumeration. For a list of possible values, see [`FileManager.VolumeEnumerationOptions`](volumeenumerationoptions.md).

## Return Value

An array of `NSURL` objects identifying the mounted volumes.

> **Important**
>
>  This method returns `nil` on platforms other than macOS.

## Discussion

This call may block if I/O is required to determine values for the requested `propertyKeys`.

## See Also

### Discovering directory contents

- [`contentsOfDirectory(at:includingPropertiesForKeys:options:)`](contentsofdirectory(at_includingpropertiesforkeys_options_)~4ccfb3.md) — Performs a shallow search of the specified directory and returns URLs for the contained items.
- [`contentsOfDirectory(atPath:)`](contentsofdirectory(atpath_)~e631cc.md) — Performs a shallow search of the specified directory and returns the paths of any contained items.
- [`enumerator(at:includingPropertiesForKeys:options:errorHandler:)`](enumerator(at_includingpropertiesforkeys_options_errorhandler_)~0abbd0.md) — Returns a directory enumerator object that can be used to perform a deep enumeration of the directory at the specified URL.
- [`enumerator(atPath:)`](enumerator(atpath_)~4044b3.md) — Returns a directory enumerator object that can be used to perform a deep enumeration of the directory at the specified path.
- [`FileManager.DirectoryEnumerator`](directoryenumerator.md) — An object that enumerates the contents of a directory.
- [`FileManager.VolumeEnumerationOptions`](volumeenumerationoptions.md) — Options for enumerating mounted volumes with the [`mountedVolumeURLs(includingResourceValuesForKeys:options:)`](mountedvolumeurls(includingresourcevaluesforkeys_options_)~830c96.md) method.
- [`subpathsOfDirectory(atPath:)`](subpathsofdirectory(atpath_)~835e75.md) — Performs a deep enumeration of the specified directory and returns the paths of all of the contained subdirectories.
- [`subpaths(atPath:)`](subpaths(atpath_)~cad2cf.md) — Returns an array of strings identifying the paths for all items in the specified directory.
