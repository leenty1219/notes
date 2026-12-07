---
title: "addFileWrapper(_:)"
path: /documentation/foundation/filewrapper/addfilewrapper(_:)
url: https://developer.apple.com/documentation/foundation/filewrapper/addfilewrapper(_:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addFileWrapper(_:)

*Instance Method*

Adds a child file wrapper to the receiver, which must be a directory file wrapper.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addFileWrapper(_ child: FileWrapper) -> String
```

## Parameters

- `child`: File wrapper to add to the directory.

## Return Value

Dictionary key used to store `fileWrapper` in the directory’s list of file wrappers. The dictionary key is a unique filename, which is the same as the passed-in file wrapper’s preferred filename unless that name is already in use as a key in the directory’s dictionary of children. See [Accessing File Wrapper Identities](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/FileWrappers/FileWrappers.html#//apple_ref/doc/uid/TP40010672-CH13-SW1) in [File System Programming Guide](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40010672) for more information about the file-wrapper list structure.

## Discussion

Use this method to add an existing file wrapper as a child of a directory file wrapper. If the file wrapper does not have a preferred filename, set the [`preferredFilename`](preferredfilename.md) property to give it one before calling [`addFileWrapper(_:)`](addfilewrapper(__)~cfafad.md). To create a new file wrapper and add it to a directory, use the [`addRegularFile(withContents:preferredFilename:)`](addregularfile(withcontents_preferredfilename_)~b4407c.md) method.

### Special Considerations

This method raises `NSInternalInconsistencyException` if the receiver is not a directory file wrapper.

This method raises `NSInvalidArgumentException` if the child file wrapper doesn’t have a preferred name.

## See Also

### Related Documentation

- [`preferredFilename`](preferredfilename.md) — The preferred filename for the file wrapper object.

### Accessing File-Wrapper Information

- [`fileWrappers`](filewrappers.md) — The file wrappers contained by a directory file wrapper.
- [`removeFileWrapper(_:)`](removefilewrapper(__)~cc1f81.md) — Removes a child file wrapper from the receiver, which must be a directory file wrapper.
- [`addFile(withPath:)`](addfile(withpath_)~6aae9b.md) — Creates a file wrapper from a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`addRegularFile(withContents:preferredFilename:)`](addregularfile(withcontents_preferredfilename_)~b4407c.md) — Creates a regular-file file wrapper with the given contents and adds it to the receiver, which must be a directory file wrapper.
- [`addSymbolicLink(withDestination:preferredFilename:)`](addsymboliclink(withdestination_preferredfilename_)~a173c6.md) — Creates a symbolic-link file wrapper pointing to a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`keyForChildFileWrapper(_:)`](keyforchildfilewrapper(__)~e1f46e.md) — Returns the dictionary key used by a directory to identify a given file wrapper.
- [`symbolicLinkDestination()`](symboliclinkdestination().md) — Provides the pathname referenced by the file wrapper object, which must be a symbolic-link file wrapper. *(deprecated)*
- [`symbolicLinkDestinationURL`](symboliclinkdestinationurl.md) — The URL referenced by the file wrapper object, which must be a symbolic-link file wrapper.
