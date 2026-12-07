---
title: "kCGPDFContextSubject"
path: /documentation/coregraphics/kcgpdfcontextsubject
url: https://developer.apple.com/documentation/coregraphics/kcgpdfcontextsubject
kind: var
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# kCGPDFContextSubject

*Global Variable*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let kCGPDFContextSubject: CFString
```

## Discussion

The subject of a document. Optional; if present, the value of this key must be a [`CFString`](../corefoundation/cfstring.md) object.

## See Also

### Metadata Keys

- [`kCGPDFContextAuthor`](kcgpdfcontextauthor.md) — The corresponding value is a string that represents the name of the person who created the document. This key is optional.
- [`kCGPDFContextCreator`](kcgpdfcontextcreator.md) — The corresponding value is a string that represents the name of the application used to produce the document. This key is optional.
- [`kCGPDFContextTitle`](kcgpdfcontexttitle.md) — The corresponding value is a string that represents the title of the document. This key is optional.
- [`kCGPDFContextOwnerPassword`](kcgpdfcontextownerpassword.md)
- [`kCGPDFContextUserPassword`](kcgpdfcontextuserpassword.md)
- [`kCGPDFContextAllowsPrinting`](kcgpdfcontextallowsprinting.md) — Whether the document allows printing when unlocked with the user password.
- [`kCGPDFContextAllowsCopying`](kcgpdfcontextallowscopying.md) — Whether the document allows copying when unlocked with the user password.
- [`kCGPDFContextOutputIntent`](kcgpdfcontextoutputintent.md)
- [`kCGPDFContextOutputIntents`](kcgpdfcontextoutputintents.md)
- [`kCGPDFContextKeywords`](kcgpdfcontextkeywords.md)
- [`kCGPDFContextEncryptionKeyLength`](kcgpdfcontextencryptionkeylength.md)
