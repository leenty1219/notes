---
title: "NSFileVersion"
path: /documentation/foundation/nsfileversion
url: https://developer.apple.com/documentation/foundation/nsfileversion
kind: class
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSFileVersion

*Class*

A snapshot of a file at a specific point in time.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSFileVersion
```

## Overview

Use the methods of this class to access, create, and manage file revisions in your app.

Each file version instance contains metadata about a single revision, including the location of the associated file, the modification date of the revision, and whether the revision is discardable.

In Mac apps, you can use file version objects to track changes to a local file over time and to prevent the loss of data during editing. When managing local versions, the document architecture creates versions at specific points in the lifetime of your application. Your application can also create versions explicitly at times that your application designates as appropriate.

In addition to managing local files, the system also uses this class to manage cloud-based files. For files in the cloud, there is usually only one version of the file at any given time. However, additional file versions may be created in cases where two different computers attempt to save the file to the cloud at the same time. In that case, one file is chosen as the current version and any other versions are tagged as being in conflict with the original. Conflict versions are reported to the appropriate file presenter objects and should be resolved as soon as possible so that the corresponding files can be removed from the cloud.

## Topics

### Getting the Version of a File

- [`currentVersionOfItem(at:)`](nsfileversion/currentversionofitem(at_)~a1bc59.md) — Returns the most recent version object for the file at the specified URL.
- [`otherVersionsOfItem(at:)`](nsfileversion/otherversionsofitem(at_)~394e11.md) — Returns all versions of the specified file except the current version.
- [`version(itemAt:forPersistentIdentifier:)`](nsfileversion/version(itemat_forpersistentidentifier_)~7c74f0.md) — Returns the version of the file that has the specified persistent ID.
- [`temporaryDirectoryURLForNewVersionOfItem(at:)`](nsfileversion/temporarydirectoryurlfornewversionofitem(at_)~5873a1.md) — Creates and returns a temporary directory to use for saving the contents of the file.

### Creating a New Version

- [`addOfItem(at:withContentsOf:options:)`](nsfileversion/addofitem(at_withcontentsof_options_)~9f8577.md) — Creates a version of the file at the specified location.

### Accessing the Version Information

- [`url`](nsfileversion/url.md) — The URL identifying the location of the file associated with the file version object.
- [`localizedName`](nsfileversion/localizedname.md) — The string containing the user-presentable name of the file version.
- [`localizedNameOfSavingComputer`](nsfileversion/localizednameofsavingcomputer.md) — The user-presentable name of the computer on which the revision was saved.
- [`modificationDate`](nsfileversion/modificationdate.md) — The modification date of the version.
- [`persistentIdentifier`](nsfileversion/persistentidentifier.md) — The identifier for this version of the file.
- [`isDiscardable`](nsfileversion/isdiscardable.md) — A Boolean value that specifies whether the system can delete the associated file at some future time.

### Handling Version Conflicts

- [`isConflict`](nsfileversion/isconflict.md) — A Boolean value indicating whether the contents of the version are in conflict with the contents of another version.
- [`isResolved`](nsfileversion/isresolved.md) — A Boolean value that indicates if the version object is in conflict or not.
- [`unresolvedConflictVersionsOfItem(at:)`](nsfileversion/unresolvedconflictversionsofitem(at_)~af4795.md) — Returns an array of version objects that are currently in conflict for the specified URL.

### Replacing and Deleting Versions

- [`replaceItem(at:options:)`](nsfileversion/replaceitem(at_options_)~fc5cf4.md) — Replace the contents of the specified file with the contents of the current version’s file.
- [`remove()`](nsfileversion/remove().md) — Remove this version object and its associated file from the version store.
- [`removeOtherVersionsOfItem(at:)`](nsfileversion/removeotherversionsofitem(at_)~670240.md) — Removes all versions of a file, except the current one, from the version store.

### Constants

- [`NSFileVersion.AddingOptions`](nsfileversion/addingoptions.md) — Options for adding a new file version.
- [`NSFileVersion.ReplacingOptions`](nsfileversion/replacingoptions.md) — Options for replacing a file version.

### Initializers

- [`init(ofItemAtURL:forPersistentIdentifier:)`](nsfileversion/init(ofitematurl_forpersistentidentifier_)~26a283.md)

### Instance Properties

- [`hasLocalContents`](nsfileversion/haslocalcontents.md) — Whether the version has local contents. Versions that are returned by +getNonlocalVersionsOfItemAtURL:completionHandler: do not initially have local contents. You can only access their contents, either directly via the URL or by invoking...
- [`hasThumbnail`](nsfileversion/hasthumbnail.md) — Whether the version has a thumbnail image available. Thumbnails for versions from +getNonlocalVersionsOfItemAtURL:completionHandler: may not immediately be available. As soon as it becomes available, this property will change from NO to ...
- [`originatorNameComponents`](nsfileversion/originatornamecomponents.md) — The name components of the user who created this version of the file. Is nil if the file is not shared or if the current user is the originator.

### Type Methods

- [`getNonlocalVersionsOfItem(at:completionHandler:)`](nsfileversion/getnonlocalversionsofitem(at_completionhandler_)~5d1daa.md) — Asynchronously returns an array of NSFileVersions associated with the file located by the given URL, or nil if there is no such file or another error occurs.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Managed file access

- [`FileHandle`](filehandle.md) — An object-oriented wrapper for a file descriptor.
- [`NSFileSecurity`](nsfilesecurity.md) — A stub class that encapsulates security information about a file.
- [`FileWrapper`](filewrapper.md) — A representation of a node (a file, directory, or symbolic link) in the file system.
