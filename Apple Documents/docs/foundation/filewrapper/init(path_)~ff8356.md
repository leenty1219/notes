---
title: "init(path:)"
path: /documentation/foundation/filewrapper/init(path:)
url: https://developer.apple.com/documentation/foundation/filewrapper/init(path:)
kind: init
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.10)"
---

# init(path:)

*Initializer*

Initializes a file wrapper instance whose kind is determined by the type of file-system node located by the path.

**Availability:** macOS 10.0+ (deprecated 10.10)

```swift
convenience init?(path: String)
```

## Parameters

- `path`: Pathname of the file-system node the file wrapper is to represent.

## Return Value

File wrapper for `node`.

## Discussion

If `node` is a directory, this method recursively creates file wrappers for each node within that directory.

### Special Considerations

Beginning with OS X v10.6, the preferred method of referring to files is with a `file://` URL. Therefore, this method has been deprecated in favor of [`init(url:options:)`](init(url_options_)-70161~97c989.md).

## See Also

### Related Documentation

- [`preferredFilename`](preferredfilename.md) — The preferred filename for the file wrapper object.
- [`filename`](filename.md) — The filename of the file wrapper object
- [`fileAttributes`](fileattributes.md) — A dictionary of file attributes.

### Creating File Wrappers

- [`init(url:options:)`](init(url_options_)-70161~97c989.md) — Initializes a file wrapper instance whose kind is determined by the type of file-system node located by the URL.
- [`init(directoryWithFileWrappers:)`](init(directorywithfilewrappers_)~9bb015.md) — Initializes the receiver as a directory file wrapper, with a given file-wrapper list.
- [`init(regularFileWithContents:)`](init(regularfilewithcontents_)~44c146.md) — Initializes the receiver as a regular-file file wrapper.
- [`init(symbolicLinkWithDestination:)`](init(symboliclinkwithdestination_)~628916.md) — Initializes the receiver as a symbolic-link file wrapper. *(deprecated)*
- [`init(symbolicLinkWithDestinationURL:)`](init(symboliclinkwithdestinationurl_)~7c8512.md) — Initializes the receiver as a symbolic-link file wrapper that links to a specified file.
- [`init(serializedRepresentation:)`](init(serializedrepresentation_)~3dd086.md) — Initializes the receiver as a regular-file file wrapper from given serialized data.
