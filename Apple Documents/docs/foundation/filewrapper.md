---
title: "FileWrapper"
path: /documentation/foundation/filewrapper
url: https://developer.apple.com/documentation/foundation/filewrapper
kind: class
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# FileWrapper

*Class*

A representation of a node (a file, directory, or symbolic link) in the file system.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class FileWrapper
```

## Overview

The [`FileWrapper`](filewrapper.md) class provides access to the attributes and contents of file system nodes. A file system node is a file, directory, or symbolic link. Instances of this class are known as file wrappers.

> **Note**
>
>  Starting in macOS 10.7, [`FileWrapper`](filewrapper.md) moved from Application Kit to Foundation. As a result of this the `icon`, and `setIcon:` methods have moved to a new category of [`FileWrapper`](filewrapper.md) that remains in Application Kit.

File wrappers represent a file system node as an object that can be displayed as an image (and possibly edited in place), saved to the file system, or transmitted to another application.

There are three types of file wrappers:

- Regular-file file wrapper: Represents a regular file.
- Directory file wrapper: Represents a directory.
- Symbolic-link file wrapper: Represents a symbolic link.

A file wrapper has these attributes:

- Filename. Name of the file system node the file wrapper represents.
- file-system attributes. See [`FileManager`](filemanager.md) for information on the contents of the `attributes` dictionary.
- Regular-file contents. Applicable only to regular-file file wrappers.
- File wrappers. Applicable only to directory file wrappers.
- Destination node. Applicable only to symbolic-link file wrappers.

## Topics

### Creating File Wrappers

- [`init(url:options:)`](filewrapper/init(url_options_)-70161~97c989.md) — Initializes a file wrapper instance whose kind is determined by the type of file-system node located by the URL.
- [`init(path:)`](filewrapper/init(path_)~ff8356.md) — Initializes a file wrapper instance whose kind is determined by the type of file-system node located by the path. *(deprecated)*
- [`init(directoryWithFileWrappers:)`](filewrapper/init(directorywithfilewrappers_)~9bb015.md) — Initializes the receiver as a directory file wrapper, with a given file-wrapper list.
- [`init(regularFileWithContents:)`](filewrapper/init(regularfilewithcontents_)~44c146.md) — Initializes the receiver as a regular-file file wrapper.
- [`init(symbolicLinkWithDestination:)`](filewrapper/init(symboliclinkwithdestination_)~628916.md) — Initializes the receiver as a symbolic-link file wrapper. *(deprecated)*
- [`init(symbolicLinkWithDestinationURL:)`](filewrapper/init(symboliclinkwithdestinationurl_)~7c8512.md) — Initializes the receiver as a symbolic-link file wrapper that links to a specified file.
- [`init(serializedRepresentation:)`](filewrapper/init(serializedrepresentation_)~3dd086.md) — Initializes the receiver as a regular-file file wrapper from given serialized data.

### Querying File Wrappers

- [`isRegularFile`](filewrapper/isregularfile.md) — This property contains a boolean value that indicates whether the file wrapper object is a regular-file.
- [`isDirectory`](filewrapper/isdirectory.md) — This property contains a boolean value indicating whether the file wrapper is a directory file wrapper.
- [`isSymbolicLink`](filewrapper/issymboliclink.md) — A boolean that indicates whether the file wrapper object is a symbolic-link file wrapper.

### Accessing File-Wrapper Information

- [`fileWrappers`](filewrapper/filewrappers.md) — The file wrappers contained by a directory file wrapper.
- [`addFileWrapper(_:)`](filewrapper/addfilewrapper(__)~cfafad.md) — Adds a child file wrapper to the receiver, which must be a directory file wrapper.
- [`removeFileWrapper(_:)`](filewrapper/removefilewrapper(__)~cc1f81.md) — Removes a child file wrapper from the receiver, which must be a directory file wrapper.
- [`addFile(withPath:)`](filewrapper/addfile(withpath_)~6aae9b.md) — Creates a file wrapper from a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`addRegularFile(withContents:preferredFilename:)`](filewrapper/addregularfile(withcontents_preferredfilename_)~b4407c.md) — Creates a regular-file file wrapper with the given contents and adds it to the receiver, which must be a directory file wrapper.
- [`addSymbolicLink(withDestination:preferredFilename:)`](filewrapper/addsymboliclink(withdestination_preferredfilename_)~a173c6.md) — Creates a symbolic-link file wrapper pointing to a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`keyForChildFileWrapper(_:)`](filewrapper/keyforchildfilewrapper(__)~e1f46e.md) — Returns the dictionary key used by a directory to identify a given file wrapper.
- [`symbolicLinkDestination()`](filewrapper/symboliclinkdestination().md) — Provides the pathname referenced by the file wrapper object, which must be a symbolic-link file wrapper. *(deprecated)*
- [`symbolicLinkDestinationURL`](filewrapper/symboliclinkdestinationurl.md) — The URL referenced by the file wrapper object, which must be a symbolic-link file wrapper.

### Updating File Wrappers

- [`needsToBeUpdated(fromPath:)`](filewrapper/needstobeupdated(frompath_)~047baa.md) — Indicates whether the file wrapper needs to be updated to match a given file-system node. *(deprecated)*
- [`matchesContents(of:)`](filewrapper/matchescontents(of_)~bdcabd.md) — Indicates whether the contents of a file wrapper matches a directory, regular file, or symbolic link on disk.
- [`update(fromPath:)`](filewrapper/update(frompath_)~6c38e8.md) — Updates the file wrapper to match a given file-system node. *(deprecated)*
- [`read(from:options:)`](filewrapper/read(from_options_)~2dff49.md) — Recursively rereads the entire contents of a file wrapper from the specified location on disk.

### Serializing

- [`serializedRepresentation`](filewrapper/serializedrepresentation.md) — The contents of the file wrapper as an opaque data object.

### Accessing Files

- [`filename`](filewrapper/filename.md) — The filename of the file wrapper object
- [`preferredFilename`](filewrapper/preferredfilename.md) — The preferred filename for the file wrapper object.
- [`fileAttributes`](filewrapper/fileattributes.md) — A dictionary of file attributes.
- [`regularFileContents`](filewrapper/regularfilecontents.md) — The contents of the file-system node associated with a regular-file file wrapper.

### Writing Files

- [`write(toFile:atomically:updateFilenames:)`](filewrapper/write(tofile_atomically_updatefilenames_)~9121f0.md) — Writes a file wrapper’s contents to a given file-system node. *(deprecated)*
- [`write(to:options:originalContentsURL:)`](filewrapper/write(to_options_originalcontentsurl_)~417af5.md) — Recursively writes the entire contents of a file wrapper to a given file-system URL.

### Working with Icons

- [`icon`](filewrapper/icon.md) — The icon that represents the file wrapper.

### Constants

- [`FileWrapper.ReadingOptions`](filewrapper/readingoptions.md) — Reading options that can be set by the [`init(url:options:)`](filewrapper/init(url_options_)-70161~97c989.md) and [`read(from:options:)`](filewrapper/read(from_options_)~2dff49.md) methods.
- [`FileWrapper.WritingOptions`](filewrapper/writingoptions.md) — Writing options that can be set by the [`write(to:options:originalContentsURL:)`](filewrapper/write(to_options_originalcontentsurl_)~417af5.md) method.

### Initializers

- [`init(URL:options:)`](filewrapper/init(url_options_)-6g2yr~2b8d3f.md)
- [`init(coder:)`](filewrapper/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Managed file access

- [`FileHandle`](filehandle.md) — An object-oriented wrapper for a file descriptor.
- [`NSFileSecurity`](nsfilesecurity.md) — A stub class that encapsulates security information about a file.
- [`NSFileVersion`](nsfileversion.md) — A snapshot of a file at a specific point in time.
