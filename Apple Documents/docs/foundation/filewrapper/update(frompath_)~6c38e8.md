---
title: "update(fromPath:)"
path: /documentation/foundation/filewrapper/update(frompath:)
url: https://developer.apple.com/documentation/foundation/filewrapper/update(frompath:)
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.10)"
---

# update(fromPath:)

*Instance Method*

Updates the file wrapper to match a given file-system node.

**Availability:** macOS 10.0+ (deprecated 10.10)

```swift
func update(fromPath path: String) -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the update is carried out, [`false`](../../swift/false.md) if it isn’t needed.

## Discussion

For a directory file wrapper, the contained file wrappers are also sent [`update(fromPath:)`](update(frompath_)~6c38e8.md) messages. If nodes in the corresponding directory on the file system have been added or removed, corresponding file wrappers are released or created as needed.

### Special Considerations

Beginning with OS X v10.6, the preferred method of referring to files is with a `file://` URL. Therefore, this method has been deprecated in favor of [`read(from:options:)`](read(from_options_)~2dff49.md).

## See Also

### Related Documentation

- [`updateAttachments(fromPath:)`](../nsmutableattributedstring/updateattachments(frompath_)~93e731.md) — Updates all attachments based on files contained in the RTFD file package at the specified file path.

### Updating File Wrappers

- [`needsToBeUpdated(fromPath:)`](needstobeupdated(frompath_)~047baa.md) — Indicates whether the file wrapper needs to be updated to match a given file-system node. *(deprecated)*
- [`matchesContents(of:)`](matchescontents(of_)~bdcabd.md) — Indicates whether the contents of a file wrapper matches a directory, regular file, or symbolic link on disk.
- [`read(from:options:)`](read(from_options_)~2dff49.md) — Recursively rereads the entire contents of a file wrapper from the specified location on disk.
