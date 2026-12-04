---
title: "FileManager.DirectoryEnumerator"
path: /documentation/foundation/filemanager/directoryenumerator
url: https://developer.apple.com/documentation/foundation/filemanager/directoryenumerator
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileManager.DirectoryEnumerator

*Class*

An object that enumerates the contents of a directory.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class DirectoryEnumerator
```

## Overview

You obtain a directory enumerator using [`FileManager`](../filemanager.md)’s [`enumerator(atPath:)`](enumerator(atpath_)~4044b3.md) method. The enumeration provides the pathnames of all files and directories contained within that directory. These pathnames are relative to the directory.

An enumeration is recursive, including the files of all subdirectories, and crosses device boundaries. An enumeration does not resolve symbolic links, or attempt to traverse symbolic links that point to directories.

## Topics

### Getting File and Directory Attributes

- [`directoryAttributes`](directoryenumerator/directoryattributes.md) — A dictionary with the attributes of the directory at which enumeration started.
- [`fileAttributes`](directoryenumerator/fileattributes.md) — A dictionary with the attributes of the most recently returned file or subdirectory (as referenced by the pathname).
- [`level`](directoryenumerator/level.md) — The number of levels deep the current object is in the directory hierarchy being enumerated.

### Skipping Subdirectories

- [`skipDescendents()`](directoryenumerator/skipdescendents().md) — Causes the receiver to skip recursion into the most recently obtained subdirectory.
- [`skipDescendants()`](directoryenumerator/skipdescendants().md) — Causes the receiver to skip recursion into the most recently obtained subdirectory.

### Instance Properties

- [`isEnumeratingDirectoryPostOrder`](directoryenumerator/isenumeratingdirectorypostorder.md)

## Relationships

### Inherits From

- [`NSEnumerator`](../nsenumerator.md) — An abstract class whose subclasses enumerate collections of objects, such as arrays and dictionaries.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSFastEnumeration`](../nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Discovering directory contents

- [`contentsOfDirectory(at:includingPropertiesForKeys:options:)`](contentsofdirectory(at_includingpropertiesforkeys_options_)~4ccfb3.md) — Performs a shallow search of the specified directory and returns URLs for the contained items.
- [`contentsOfDirectory(atPath:)`](contentsofdirectory(atpath_)~e631cc.md) — Performs a shallow search of the specified directory and returns the paths of any contained items.
- [`enumerator(at:includingPropertiesForKeys:options:errorHandler:)`](enumerator(at_includingpropertiesforkeys_options_errorhandler_)~0abbd0.md) — Returns a directory enumerator object that can be used to perform a deep enumeration of the directory at the specified URL.
- [`enumerator(atPath:)`](enumerator(atpath_)~4044b3.md) — Returns a directory enumerator object that can be used to perform a deep enumeration of the directory at the specified path.
- [`mountedVolumeURLs(includingResourceValuesForKeys:options:)`](mountedvolumeurls(includingresourcevaluesforkeys_options_)~830c96.md) — Returns an array of URLs that identify the mounted volumes available on the device.
- [`FileManager.VolumeEnumerationOptions`](volumeenumerationoptions.md) — Options for enumerating mounted volumes with the [`mountedVolumeURLs(includingResourceValuesForKeys:options:)`](mountedvolumeurls(includingresourcevaluesforkeys_options_)~830c96.md) method.
- [`subpathsOfDirectory(atPath:)`](subpathsofdirectory(atpath_)~835e75.md) — Performs a deep enumeration of the specified directory and returns the paths of all of the contained subdirectories.
- [`subpaths(atPath:)`](subpaths(atpath_)~cad2cf.md) — Returns an array of strings identifying the paths for all items in the specified directory.
