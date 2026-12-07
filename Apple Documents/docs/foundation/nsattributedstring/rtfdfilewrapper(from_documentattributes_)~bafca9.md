---
title: "rtfdFileWrapper(from:documentAttributes:)"
path: /documentation/foundation/nsattributedstring/rtfdfilewrapper(from:documentattributes:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/rtfdfilewrapper(from:documentattributes:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# rtfdFileWrapper(from:documentAttributes:)

*Instance Method*

Returns a file wrapper object that contains an RTFD document corresponding to the characters and attributes within the specified range.

**Availability:** macOS 10.0+

```swift
func rtfdFileWrapper(from range: NSRange, documentAttributes dict: [NSAttributedString.DocumentAttributeKey : Any] = [:]) -> FileWrapper?
```

## Parameters

- `range`: The range.
- `dict`: A required dictionary specifying the document attributes. The dictionary contains values from `Document Types` and must at least contain `NSDocumentTypeDocumentAttribute`.

## Return Value

A file wrapper containing the RTFD data.

## Discussion

The file wrapper also includes the document-level attributes in `docAttributes`, as explained in [RTF Files and Attributed Strings](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/TextAttributes/RTFAndAttrStrings.html#//apple_ref/doc/uid/20000164).

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `aRange` lies beyond the end of the receiver’s characters.

You can save the file wrapper using the [`write(toFile:atomically:updateFilenames:)`](../filewrapper/write(tofile_atomically_updatefilenames_)~9121f0.md) method of [`FileWrapper`](../filewrapper.md).

## See Also

### Exporting the string as data

- [`data(from:documentAttributes:)`](data(from_documentattributes_)~036e8a.md) — Returns a data object that contains a text stream corresponding to the characters and attributes within the specified range.
- [`fileWrapper(from:documentAttributes:)`](filewrapper(from_documentattributes_)~d21334.md) — Returns a file wrapper object that contains a text stream corresponding to the characters and attributes within the specified range.
- [`docFormat(from:documentAttributes:)`](docformat(from_documentattributes_)~f94850.md) — Returns a data object that contains a Microsoft Word–format stream corresponding to the characters and attributes within the specified range.
- [`rtf(from:documentAttributes:)`](rtf(from_documentattributes_)~09f70d.md) — Returns a data object that contains an RTF stream corresponding to the characters and attributes within the specified range, omitting all attachment attributes.
- [`rtfd(from:documentAttributes:)`](rtfd(from_documentattributes_)~dd7781.md) — Returns a data object that contains an RTFD stream corresponding to the characters and attributes within the specified range.
