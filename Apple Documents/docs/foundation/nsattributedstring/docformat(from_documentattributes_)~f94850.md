---
title: "docFormat(from:documentAttributes:)"
path: /documentation/foundation/nsattributedstring/docformat(from:documentattributes:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/docformat(from:documentattributes:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# docFormat(from:documentAttributes:)

*Instance Method*

Returns a data object that contains a Microsoft Word–format stream corresponding to the characters and attributes within the specified range.

**Availability:** macOS 10.0+

```swift
func docFormat(from range: NSRange, documentAttributes dict: [NSAttributedString.DocumentAttributeKey : Any] = [:]) -> Data?
```

## Parameters

- `range`: The range.
- `dict`: A required dictionary specifying the document attributes. The dictionary contains values from `Document Types` and must at least contain [`documentType`](documentattributekey/documenttype.md).

## Return Value

Returns a data object containing the attributed string as a Microsoft Word doc file.

## Discussion

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `range` lies beyond the end of the receiver’s characters.

## See Also

### Exporting the string as data

- [`data(from:documentAttributes:)`](data(from_documentattributes_)~036e8a.md) — Returns a data object that contains a text stream corresponding to the characters and attributes within the specified range.
- [`fileWrapper(from:documentAttributes:)`](filewrapper(from_documentattributes_)~d21334.md) — Returns a file wrapper object that contains a text stream corresponding to the characters and attributes within the specified range.
- [`rtf(from:documentAttributes:)`](rtf(from_documentattributes_)~09f70d.md) — Returns a data object that contains an RTF stream corresponding to the characters and attributes within the specified range, omitting all attachment attributes.
- [`rtfd(from:documentAttributes:)`](rtfd(from_documentattributes_)~dd7781.md) — Returns a data object that contains an RTFD stream corresponding to the characters and attributes within the specified range.
- [`rtfdFileWrapper(from:documentAttributes:)`](rtfdfilewrapper(from_documentattributes_)~bafca9.md) — Returns a file wrapper object that contains an RTFD document corresponding to the characters and attributes within the specified range.
