---
title: "removeFileWrapper(_:)"
path: /documentation/foundation/filewrapper/removefilewrapper(_:)
url: https://developer.apple.com/documentation/foundation/filewrapper/removefilewrapper(_:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeFileWrapper(_:)

*Instance Method*

Removes a child file wrapper from the receiver, which must be a directory file wrapper.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeFileWrapper(_ child: FileWrapper)
```

## Parameters

- `child`: File wrapper to remove from the directory.

## Discussion

This method raises `NSInternalInconsistencyException` if the receiver is not a directory file wrapper.

## See Also

### Accessing File-Wrapper Information

- [`fileWrappers`](filewrappers.md) — The file wrappers contained by a directory file wrapper.
- [`addFileWrapper(_:)`](addfilewrapper(__)~cfafad.md) — Adds a child file wrapper to the receiver, which must be a directory file wrapper.
- [`addFile(withPath:)`](addfile(withpath_)~6aae9b.md) — Creates a file wrapper from a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`addRegularFile(withContents:preferredFilename:)`](addregularfile(withcontents_preferredfilename_)~b4407c.md) — Creates a regular-file file wrapper with the given contents and adds it to the receiver, which must be a directory file wrapper.
- [`addSymbolicLink(withDestination:preferredFilename:)`](addsymboliclink(withdestination_preferredfilename_)~a173c6.md) — Creates a symbolic-link file wrapper pointing to a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`keyForChildFileWrapper(_:)`](keyforchildfilewrapper(__)~e1f46e.md) — Returns the dictionary key used by a directory to identify a given file wrapper.
- [`symbolicLinkDestination()`](symboliclinkdestination().md) — Provides the pathname referenced by the file wrapper object, which must be a symbolic-link file wrapper. *(deprecated)*
- [`symbolicLinkDestinationURL`](symboliclinkdestinationurl.md) — The URL referenced by the file wrapper object, which must be a symbolic-link file wrapper.
