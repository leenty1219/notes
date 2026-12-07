---
title: "addRegularFile(withContents:preferredFilename:)"
path: /documentation/foundation/filewrapper/addregularfile(withcontents:preferredfilename:)
url: https://developer.apple.com/documentation/foundation/filewrapper/addregularfile(withcontents:preferredfilename:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addRegularFile(withContents:preferredFilename:)

*Instance Method*

Creates a regular-file file wrapper with the given contents and adds it to the receiver, which must be a directory file wrapper.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addRegularFile(withContents data: Data, preferredFilename fileName: String) -> String
```

## Parameters

- `data`: Contents for the new regular-file file wrapper.
- `fileName`: Preferred filename for the new regular-file file wrapper.

## Return Value

Dictionary key used to store the new file wrapper in the directory’s list of file wrappers. The dictionary key is a unique filename, which is the same as the passed-in file wrapper’s preferred filename unless that name is already in use as a key in the directory’s dictionary of children. See [Accessing File Wrapper Identities](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/FileWrappers/FileWrappers.html#//apple_ref/doc/uid/TP40010672-CH13-SW1) in [File System Programming Guide](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40010672) for more information about the file-wrapper list structure.

## Discussion

This is a convenience method. The default implementation allocates a new file wrapper, initializes it with [`init(regularFileWithContents:)`](init(regularfilewithcontents_)~44c146.md), set its [`preferredFilename`](preferredfilename.md) property, adds it to the directory with [`addFileWrapper(_:)`](addfilewrapper(__)~cfafad.md), and returns what [`addFileWrapper(_:)`](addfilewrapper(__)~cfafad.md) returned.

### Special Considerations

This method raises `NSInternalInconsistencyException` if the receiver is not a directory file wrapper.

This method raises `NSInvalidArgumentException` if you pass `nil` or an empty value for `filename`.

## See Also

### Accessing File-Wrapper Information

- [`fileWrappers`](filewrappers.md) — The file wrappers contained by a directory file wrapper.
- [`addFileWrapper(_:)`](addfilewrapper(__)~cfafad.md) — Adds a child file wrapper to the receiver, which must be a directory file wrapper.
- [`removeFileWrapper(_:)`](removefilewrapper(__)~cc1f81.md) — Removes a child file wrapper from the receiver, which must be a directory file wrapper.
- [`addFile(withPath:)`](addfile(withpath_)~6aae9b.md) — Creates a file wrapper from a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`addSymbolicLink(withDestination:preferredFilename:)`](addsymboliclink(withdestination_preferredfilename_)~a173c6.md) — Creates a symbolic-link file wrapper pointing to a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`keyForChildFileWrapper(_:)`](keyforchildfilewrapper(__)~e1f46e.md) — Returns the dictionary key used by a directory to identify a given file wrapper.
- [`symbolicLinkDestination()`](symboliclinkdestination().md) — Provides the pathname referenced by the file wrapper object, which must be a symbolic-link file wrapper. *(deprecated)*
- [`symbolicLinkDestinationURL`](symboliclinkdestinationurl.md) — The URL referenced by the file wrapper object, which must be a symbolic-link file wrapper.
