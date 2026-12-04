---
title: "needsToBeUpdated(fromPath:)"
path: /documentation/foundation/filewrapper/needstobeupdated(frompath:)
url: https://developer.apple.com/documentation/foundation/filewrapper/needstobeupdated(frompath:)
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.10)"
---

# needsToBeUpdated(fromPath:)

*Instance Method*

Indicates whether the file wrapper needs to be updated to match a given file-system node.

**Availability:** macOS 10.0+ (deprecated 10.10)

```swift
func needsToBeUpdated(fromPath path: String) -> Bool
```

## Parameters

- `path`: File-System node with which to compare the file wrapper.

## Return Value

[`false`](../../swift/false.md) when the file wrapper needs to be updated to match `node`, [`false`](../../swift/false.md) otherwise.

## Discussion

This table describes which attributes of the file wrapper and `node` are compared to determine whether the file wrapper needs to be updated:

| File-wrapper type | Comparison determinants |
|---|---|
| Regular file | Modification date and access permissions. |
| Directory | Member hierarchy (recursive). |
| Symbolic link | Destination pathname. |

### Special Considerations

Beginning with OS X v10.6, the preferred method of referring to files is with a `file://` URL. Therefore, this method has been deprecated in favor of [`matchesContents(of:)`](matchescontents(of_)~bdcabd.md).

## See Also

### Related Documentation

- [`fileAttributes`](fileattributes.md) — A dictionary of file attributes.

### Updating File Wrappers

- [`matchesContents(of:)`](matchescontents(of_)~bdcabd.md) — Indicates whether the contents of a file wrapper matches a directory, regular file, or symbolic link on disk.
- [`update(fromPath:)`](update(frompath_)~6c38e8.md) — Updates the file wrapper to match a given file-system node. *(deprecated)*
- [`read(from:options:)`](read(from_options_)~2dff49.md) — Recursively rereads the entire contents of a file wrapper from the specified location on disk.
