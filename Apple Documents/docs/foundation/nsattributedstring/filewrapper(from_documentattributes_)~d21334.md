---
title: "fileWrapper(from:documentAttributes:)"
path: /documentation/foundation/nsattributedstring/filewrapper(from:documentattributes:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/filewrapper(from:documentattributes:)
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# fileWrapper(from:documentAttributes:)

*Instance Method*

Returns a file wrapper object that contains a text stream corresponding to the characters and attributes within the specified range.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func fileWrapper(from range: NSRange, documentAttributes dict: [NSAttributedString.DocumentAttributeKey : Any] = [:]) throws -> FileWrapper
```

## Parameters

- `range`: The range.
- `dict`: A required dictionary specifying the document attributes. The dictionary contains values from `Document Types` and must at least contain [`documentType`](documentattributekey/documenttype.md).

## Return Value

Returns a file wrapper for the appropriate document type, or `nil` if failure. When `nil`, `error` encapsulates the error information.

## Discussion

Raises an [`rangeException`](../nsexceptionname/rangeexception.md) if any part of `range` lies beyond the end of the receiver’s characters.

> **Handling Errors in Swift**
>
>  In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Exporting the string as data

- [`data(from:documentAttributes:)`](data(from_documentattributes_)~036e8a.md) — Returns a data object that contains a text stream corresponding to the characters and attributes within the specified range.
- [`docFormat(from:documentAttributes:)`](docformat(from_documentattributes_)~f94850.md) — Returns a data object that contains a Microsoft Word–format stream corresponding to the characters and attributes within the specified range.
- [`rtf(from:documentAttributes:)`](rtf(from_documentattributes_)~09f70d.md) — Returns a data object that contains an RTF stream corresponding to the characters and attributes within the specified range, omitting all attachment attributes.
- [`rtfd(from:documentAttributes:)`](rtfd(from_documentattributes_)~dd7781.md) — Returns a data object that contains an RTFD stream corresponding to the characters and attributes within the specified range.
- [`rtfdFileWrapper(from:documentAttributes:)`](rtfdfilewrapper(from_documentattributes_)~bafca9.md) — Returns a file wrapper object that contains an RTFD document corresponding to the characters and attributes within the specified range.
