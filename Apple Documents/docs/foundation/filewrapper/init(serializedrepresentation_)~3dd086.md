---
title: "init(serializedRepresentation:)"
path: /documentation/foundation/filewrapper/init(serializedrepresentation:)
url: https://developer.apple.com/documentation/foundation/filewrapper/init(serializedrepresentation:)
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(serializedRepresentation:)

*Initializer*

Initializes the receiver as a regular-file file wrapper from given serialized data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(serializedRepresentation serializeRepresentation: Data)
```

## Parameters

- `serializeRepresentation`: Serialized representation of a file wrapper in the format used for the `NSFileContentsPboardType` pasteboard type. Data of this format is returned by such methods as [`serializedRepresentation`](serializedrepresentation.md) and [`rtfd(from:documentAttributes:)`](../nsattributedstring/rtfd(from_documentattributes_)~dd7781.md) ([`NSAttributedString`](../nsattributedstring.md)).

## Return Value

Regular-file file wrapper initialized from `serializedRepresentation`.

## Discussion

The file wrapper is not associated with a file-system node until you save it using [`write(to:options:originalContentsURL:)`](write(to_options_originalcontentsurl_)~417af5.md).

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
- [`init(symbolicLinkWithDestinationURL:)`](init(symboliclinkwithdestinationurl_)~7c8512.md) — Initializes the receiver as a symbolic-link file wrapper that links to a specified file.
