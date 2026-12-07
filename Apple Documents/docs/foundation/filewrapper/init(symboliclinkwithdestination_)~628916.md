---
title: "init(symbolicLinkWithDestination:)"
path: /documentation/foundation/filewrapper/init(symboliclinkwithdestination:)
url: https://developer.apple.com/documentation/foundation/filewrapper/init(symboliclinkwithdestination:)
kind: init
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.10)"
---

# init(symbolicLinkWithDestination:)

*Initializer*

Initializes the receiver as a symbolic-link file wrapper.

**Availability:** macOS 10.0+ (deprecated 10.10)

```swift
convenience init(symbolicLinkWithDestination path: String)
```

## Parameters

- `path`: Pathname the receiver is to represent.

## Return Value

Initialized symbolic-link file wrapper referencing `node`.

## Discussion

The receiver is not associated to a file-system node until you save it using [`write(toFile:atomically:updateFilenames:)`](write(tofile_atomically_updatefilenames_)~9121f0.md). It’s also initialized with open permissions; anyone can read or write the disk representations it saves.

### Special Considerations

Beginning with OS X v10.6, the preferred method of referring to files is with a `file://` URL. Therefore, this method has been deprecated in favor of [`init(symbolicLinkWithDestinationURL:)`](init(symboliclinkwithdestinationurl_)~7c8512.md).

## See Also

### Related Documentation

- [`preferredFilename`](preferredfilename.md) — The preferred filename for the file wrapper object.
- [`filename`](filename.md) — The filename of the file wrapper object
- [`fileAttributes`](fileattributes.md) — A dictionary of file attributes.

### Creating File Wrappers

- [`init(url:options:)`](init(url_options_)-70161~97c989.md) — Initializes a file wrapper instance whose kind is determined by the type of file-system node located by the URL.
- [`init(path:)`](init(path_)~ff8356.md) — Initializes a file wrapper instance whose kind is determined by the type of file-system node located by the path. *(deprecated)*
- [`init(directoryWithFileWrappers:)`](init(directorywithfilewrappers_)~9bb015.md) — Initializes the receiver as a directory file wrapper, with a given file-wrapper list.
- [`init(regularFileWithContents:)`](init(regularfilewithcontents_)~44c146.md) — Initializes the receiver as a regular-file file wrapper.
- [`init(symbolicLinkWithDestinationURL:)`](init(symboliclinkwithdestinationurl_)~7c8512.md) — Initializes the receiver as a symbolic-link file wrapper that links to a specified file.
- [`init(serializedRepresentation:)`](init(serializedrepresentation_)~3dd086.md) — Initializes the receiver as a regular-file file wrapper from given serialized data.
