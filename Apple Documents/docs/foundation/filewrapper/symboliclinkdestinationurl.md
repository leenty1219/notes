---
title: "symbolicLinkDestinationURL"
path: /documentation/foundation/filewrapper/symboliclinkdestinationurl
url: https://developer.apple.com/documentation/foundation/filewrapper/symboliclinkdestinationurl
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# symbolicLinkDestinationURL

*Instance Property*

The URL referenced by the file wrapper object, which must be a symbolic-link file wrapper.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var symbolicLinkDestinationURL: URL? { get }
```

## Discussion

This property may contain `nil` if the user modifies the symbolic link after you call [`read(from:options:)`](read(from_options_)~2dff49.md) or [`init(url:options:)`](init(url_options_)-70161~97c989.md) but before [`FileWrapper`](../filewrapper.md) has read the contents of the link.  Use the [`immediate`](readingoptions/immediate.md) reading option to reduce the likelihood of that problem.

### Special Considerations

This property raises `NSInternalInconsistencyException` if the file wrapper object is not a symbolic-link file wrapper.

## See Also

### Accessing File-Wrapper Information

- [`fileWrappers`](filewrappers.md) — The file wrappers contained by a directory file wrapper.
- [`addFileWrapper(_:)`](addfilewrapper(__)~cfafad.md) — Adds a child file wrapper to the receiver, which must be a directory file wrapper.
- [`removeFileWrapper(_:)`](removefilewrapper(__)~cc1f81.md) — Removes a child file wrapper from the receiver, which must be a directory file wrapper.
- [`addFile(withPath:)`](addfile(withpath_)~6aae9b.md) — Creates a file wrapper from a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`addRegularFile(withContents:preferredFilename:)`](addregularfile(withcontents_preferredfilename_)~b4407c.md) — Creates a regular-file file wrapper with the given contents and adds it to the receiver, which must be a directory file wrapper.
- [`addSymbolicLink(withDestination:preferredFilename:)`](addsymboliclink(withdestination_preferredfilename_)~a173c6.md) — Creates a symbolic-link file wrapper pointing to a given file-system node and adds it to the receiver, which must be a directory file wrapper. *(deprecated)*
- [`keyForChildFileWrapper(_:)`](keyforchildfilewrapper(__)~e1f46e.md) — Returns the dictionary key used by a directory to identify a given file wrapper.
- [`symbolicLinkDestination()`](symboliclinkdestination().md) — Provides the pathname referenced by the file wrapper object, which must be a symbolic-link file wrapper. *(deprecated)*
