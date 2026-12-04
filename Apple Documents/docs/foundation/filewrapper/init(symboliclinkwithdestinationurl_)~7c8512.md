---
title: "init(symbolicLinkWithDestinationURL:)"
path: /documentation/foundation/filewrapper/init(symboliclinkwithdestinationurl:)
url: https://developer.apple.com/documentation/foundation/filewrapper/init(symboliclinkwithdestinationurl:)
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(symbolicLinkWithDestinationURL:)

*Initializer*

Initializes the receiver as a symbolic-link file wrapper that links to a specified file.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(symbolicLinkWithDestinationURL url: URL)
```

## Parameters

- `url`: URL of the file the file wrapper is to reference.

## Return Value

Initialized symbolic-link file wrapper referencing `url`.

## Discussion

The file wrapper is not associated with a file-system node until you save it using [`write(to:options:originalContentsURL:)`](write(to_options_originalcontentsurl_)~417af5.md).

The file wrapper is initialized with open permissions: anyone can modify or read the file reference. .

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
- [`init(symbolicLinkWithDestination:)`](init(symboliclinkwithdestination_)~628916.md) — Initializes the receiver as a symbolic-link file wrapper. *(deprecated)*
- [`init(serializedRepresentation:)`](init(serializedrepresentation_)~3dd086.md) — Initializes the receiver as a regular-file file wrapper from given serialized data.
