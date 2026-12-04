---
title: "rtf(from:documentAttributes:)"
path: /documentation/foundation/nsattributedstring/rtf(from:documentattributes:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/rtf(from:documentattributes:)
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# rtf(from:documentAttributes:)

*Instance Method*

Returns a data object that contains an RTF stream corresponding to the characters and attributes within the specified range, omitting all attachment attributes.

**Availability:** macOS 10.0+

```swift
func rtf(from range: NSRange, documentAttributes dict: [NSAttributedString.DocumentAttributeKey : Any] = [:]) -> Data?
```

## Parameters

- `range`: The range.
- `dict`: A required dictionary specifying the document attributes. The dictionary contains values from `Document Types` and must at least contain [`documentType`](documentattributekey/documenttype.md).

## Return Value

A data object containing an RTF stream for the attributed string.

## Discussion

Writes the document-level attributes in `docAttributes`, as explained in [RTF Files and Attributed Strings](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/TextAttributes/RTFAndAttrStrings.html#//apple_ref/doc/uid/20000164).

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `aRange` lies beyond the end of the receiver’s characters.

When writing data to the pasteboard, you can use the `NSData` object as the first argument to the [`NSPasteboard`](../../appkit/nspasteboard.md) method [`setData(_:forType:)`](../../appkit/nspasteboard/setdata(__fortype_)~4eea72.md), with a second argument of `NSRTFPboardType`. Although this method strips attachments, it leaves the attachment characters in the text itself. The `NSText` method  [`rtf(from:)`](../../appkit/nstext/rtf(from_)~edc59f.md), on the other hand, does strip attachment characters when extracting RTF.

## See Also

### Exporting the string as data

- [`data(from:documentAttributes:)`](data(from_documentattributes_)~036e8a.md) — Returns a data object that contains a text stream corresponding to the characters and attributes within the specified range.
- [`fileWrapper(from:documentAttributes:)`](filewrapper(from_documentattributes_)~d21334.md) — Returns a file wrapper object that contains a text stream corresponding to the characters and attributes within the specified range.
- [`docFormat(from:documentAttributes:)`](docformat(from_documentattributes_)~f94850.md) — Returns a data object that contains a Microsoft Word–format stream corresponding to the characters and attributes within the specified range.
- [`rtfd(from:documentAttributes:)`](rtfd(from_documentattributes_)~dd7781.md) — Returns a data object that contains an RTFD stream corresponding to the characters and attributes within the specified range.
- [`rtfdFileWrapper(from:documentAttributes:)`](rtfdfilewrapper(from_documentattributes_)~bafca9.md) — Returns a file wrapper object that contains an RTFD document corresponding to the characters and attributes within the specified range.
