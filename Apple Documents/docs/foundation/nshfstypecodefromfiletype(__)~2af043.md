---
title: "NSHFSTypeCodeFromFileType(_:)"
path: /documentation/foundation/nshfstypecodefromfiletype(_:)
url: https://developer.apple.com/documentation/foundation/nshfstypecodefromfiletype(_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSHFSTypeCodeFromFileType(_:)

*Function*

Returns a file type code.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSHFSTypeCodeFromFileType(_ fileTypeString: String!) -> OSType
```

## Parameters

- `fileTypeString`: A string of the sort encoded by `NSFileTypeForHFSTypeCode()`.

## Return Value

The HFS file type code corresponding to `fileTypeString`, or `0` if it cannot be found.

## See Also

### Working with HFS file types

- [`NSFileTypeForHFSTypeCode(_:)`](nsfiletypeforhfstypecode(__)~294160.md) — Returns a string encoding a file type code.
- [`NSHFSTypeOfFile(_:)`](nshfstypeoffile(__)~02187b.md) — Returns a string encoding a file type.
