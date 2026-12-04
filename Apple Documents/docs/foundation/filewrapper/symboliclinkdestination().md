---
title: "symbolicLinkDestination()"
path: /documentation/foundation/filewrapper/symboliclinkdestination()
url: https://developer.apple.com/documentation/foundation/filewrapper/symboliclinkdestination()
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.10)"
---

# symbolicLinkDestination()

*Instance Method*

Provides the pathname referenced by the file wrapper object, which must be a symbolic-link file wrapper.

**Availability:** macOS 10.0+ (deprecated 10.10)

```swift
func symbolicLinkDestination() -> String
```

## Return Value

Pathname the file wrapper references (the destination of the symbolic link the file wrapper represents).

## Discussion

Beginning with OS X v10.6, the preferred method of referring to files is with a `file://` URL. Therefore, this method has been deprecated in favor of [`symbolicLinkDestinationURL`](symboliclinkdestinationurl.md).

This method raises `NSInternalInconsistencyException` if the receiver is not a symbolic-link file wrapper.

## See Also

### Accessing File-Wrapper Information

- [`fileWrappers`](filewrappers.md) — The file wrappers contained by a directory file wrapper.
- [`addFileWrapper(_:)`](addfilewrapper(__)~cfafad.md) — Adds a child file wrapper to the receiver, which must be a directory file wrapper.
- [`removeFileWrapper(_:)`](removefilewrapper(__)~cc1f81.md) — Removes a child file wrapper from the receiver, which must be a directory file wrapper.
- [`addFile(withPath:)`](addfile(withpath_)~6aae9b.md) — Creates a file wrapper from a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`addRegularFile(withContents:preferredFilename:)`](addregularfile(withcontents_preferredfilename_)~b4407c.md) — Creates a regular-file file wrapper with the given contents and adds it to the receiver, which must be a directory file wrapper.
- [`addSymbolicLink(withDestination:preferredFilename:)`](addsymboliclink(withdestination_preferredfilename_)~a173c6.md) — Creates a symbolic-link file wrapper pointing to a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`keyForChildFileWrapper(_:)`](keyforchildfilewrapper(__)~e1f46e.md) — Returns the dictionary key used by a directory to identify a given file wrapper.
- [`symbolicLinkDestinationURL`](symboliclinkdestinationurl.md) — The URL referenced by the file wrapper object, which must be a symbolic-link file wrapper.
