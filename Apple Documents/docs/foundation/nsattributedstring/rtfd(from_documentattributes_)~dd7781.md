---
title: "rtfd(from:documentAttributes:)"
path: /documentation/foundation/nsattributedstring/rtfd(from:documentattributes:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/rtfd(from:documentattributes:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# rtfd(from:documentAttributes:)

*Instance Method*

Returns a data object that contains an RTFD stream corresponding to the characters and attributes within the specified range.

**Availability:** macOS 10.0+

```swift
func rtfd(from range: NSRange, documentAttributes dict: [NSAttributedString.DocumentAttributeKey : Any] = [:]) -> Data?
```

## Parameters

- `range`: The range.
- `dict`: A required dictionary specifying the document attributes. The dictionary contains values from `Document Types` and must at least contain [`documentType`](documentattributekey/documenttype.md).

## Return Value

A data object containing the RTFD stream containing the characters and attributes.

## Discussion

Writes the document-level attributes in `docAttributes`, as explained in [RTF Files and Attributed Strings](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/TextAttributes/RTFAndAttrStrings.html#//apple_ref/doc/uid/20000164).

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `aRange` lies beyond the end of the receiver’s characters.

When writing data to the pasteboard, you can use the `NSData` object as the first argument to the [`NSPasteboard`](../../appkit/nspasteboard.md) method [`setData(_:forType:)`](../../appkit/nspasteboard/setdata(__fortype_)~4eea72.md), with a second argument of `NSRTFPboardType`.

## See Also

### Exporting the string as data

- [`data(from:documentAttributes:)`](data(from_documentattributes_)~036e8a.md) — Returns a data object that contains a text stream corresponding to the characters and attributes within the specified range.
- [`fileWrapper(from:documentAttributes:)`](filewrapper(from_documentattributes_)~d21334.md) — Returns a file wrapper object that contains a text stream corresponding to the characters and attributes within the specified range.
- [`docFormat(from:documentAttributes:)`](docformat(from_documentattributes_)~f94850.md) — Returns a data object that contains a Microsoft Word–format stream corresponding to the characters and attributes within the specified range.
- [`rtf(from:documentAttributes:)`](rtf(from_documentattributes_)~09f70d.md) — Returns a data object that contains an RTF stream corresponding to the characters and attributes within the specified range, omitting all attachment attributes.
- [`rtfdFileWrapper(from:documentAttributes:)`](rtfdfilewrapper(from_documentattributes_)~bafca9.md) — Returns a file wrapper object that contains an RTFD document corresponding to the characters and attributes within the specified range.
