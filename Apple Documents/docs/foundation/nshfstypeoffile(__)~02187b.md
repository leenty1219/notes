---
title: "NSHFSTypeOfFile(_:)"
path: /documentation/foundation/nshfstypeoffile(_:)
url: https://developer.apple.com/documentation/foundation/nshfstypeoffile(_:)
kind: func
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSHFSTypeOfFile(_:)

*Function*

Returns a string encoding a file type.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func NSHFSTypeOfFile(_ fullFilePath: String!) -> String!
```

## Parameters

- `fullFilePath`: The full absolute path of a file.

## Return Value

A string that encodes `fullFilePath`’s HFS file type, or `nil` if the operation was not successful

## See Also

### Working with HFS file types

- [`NSFileTypeForHFSTypeCode(_:)`](nsfiletypeforhfstypecode(__)~294160.md) — Returns a string encoding a file type code.
- [`NSHFSTypeCodeFromFileType(_:)`](nshfstypecodefromfiletype(__)~2af043.md) — Returns a file type code.
