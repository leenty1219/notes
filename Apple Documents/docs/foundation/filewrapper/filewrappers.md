---
title: "fileWrappers"
path: /documentation/foundation/filewrapper/filewrappers
url: https://developer.apple.com/documentation/foundation/filewrapper/filewrappers
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileWrappers

*Instance Property*

The file wrappers contained by a directory file wrapper.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var fileWrappers: [String : FileWrapper]? { get }
```

## Discussion

The dictionary contains entries whose values are the file wrappers and whose keys are the unique filenames that have been assigned to each one. See [Accessing File Wrapper Identities](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/FileWrappers/FileWrappers.html#//apple_ref/doc/uid/TP40010672-CH13-SW1) in [File System Programming Guide](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40010672) for more information about the file-wrapper list structure.

This property may contain `nil` if the user modifies the directory after you call [`read(from:options:)`](read(from_options_)~2dff49.md) or [`init(url:options:)`](init(url_options_)-70161~97c989.md) but before [`FileWrapper`](../filewrapper.md) has read the contents of the directory.  Use the [`immediate`](readingoptions/immediate.md) reading option to reduce the likelihood of that problem.

### Special Considerations

This property raises `NSInternalInconsistencyException` if the file wrapper object is not a directory file wrapper.

## See Also

### Related Documentation

- [`filename`](filename.md) — The filename of the file wrapper object

### Accessing File-Wrapper Information

- [`addFileWrapper(_:)`](addfilewrapper(__)~cfafad.md) — Adds a child file wrapper to the receiver, which must be a directory file wrapper.
- [`removeFileWrapper(_:)`](removefilewrapper(__)~cc1f81.md) — Removes a child file wrapper from the receiver, which must be a directory file wrapper.
- [`addFile(withPath:)`](addfile(withpath_)~6aae9b.md) — Creates a file wrapper from a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`addRegularFile(withContents:preferredFilename:)`](addregularfile(withcontents_preferredfilename_)~b4407c.md) — Creates a regular-file file wrapper with the given contents and adds it to the receiver, which must be a directory file wrapper.
- [`addSymbolicLink(withDestination:preferredFilename:)`](addsymboliclink(withdestination_preferredfilename_)~a173c6.md) — Creates a symbolic-link file wrapper pointing to a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`keyForChildFileWrapper(_:)`](keyforchildfilewrapper(__)~e1f46e.md) — Returns the dictionary key used by a directory to identify a given file wrapper.
- [`symbolicLinkDestination()`](symboliclinkdestination().md) — Provides the pathname referenced by the file wrapper object, which must be a symbolic-link file wrapper. *(deprecated)*
- [`symbolicLinkDestinationURL`](symboliclinkdestinationurl.md) — The URL referenced by the file wrapper object, which must be a symbolic-link file wrapper.
