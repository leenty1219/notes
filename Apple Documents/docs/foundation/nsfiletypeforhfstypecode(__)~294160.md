---
title: "NSFileTypeForHFSTypeCode(_:)"
path: /documentation/foundation/nsfiletypeforhfstypecode(_:)
url: https://developer.apple.com/documentation/foundation/nsfiletypeforhfstypecode(_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSFileTypeForHFSTypeCode(_:)

*Function*

Returns a string encoding a file type code.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSFileTypeForHFSTypeCode(_ hfsFileTypeCode: OSType) -> String!
```

## Parameters

- `hfsFileTypeCode`: An HFS file type code.

## Return Value

A string that encodes `hfsFileTypeCode`.

## See Also

### Working with HFS file types

- [`NSHFSTypeCodeFromFileType(_:)`](nshfstypecodefromfiletype(__)~2af043.md) — Returns a file type code.
- [`NSHFSTypeOfFile(_:)`](nshfstypeoffile(__)~02187b.md) — Returns a string encoding a file type.
