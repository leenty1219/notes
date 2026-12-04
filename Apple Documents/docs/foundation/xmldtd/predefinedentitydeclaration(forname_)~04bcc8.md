---
title: "predefinedEntityDeclaration(forName:)"
path: /documentation/foundation/xmldtd/predefinedentitydeclaration(forname:)
url: https://developer.apple.com/documentation/foundation/xmldtd/predefinedentitydeclaration(forname:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# predefinedEntityDeclaration(forName:)

*Type Method*

Returns a DTD node representing the predefined entity declaration with the specified name.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class func predefinedEntityDeclaration(forName name: String) -> XMLDTDNode?
```

## Parameters

- `name`: A string identifying a predefined entity declaration.

## Return Value

An autoreleased [`XMLDTDNode`](../xmldtdnode.md) object, or `nil` if there is no match for `name`.

## Discussion

The five predefined entity references (or character references) are “<” (less-than sign), “>” (greater-than sign), “&” (ampersand), “"” (quotation mark), and “'” (apostrophe).

## See Also

### Getting DTD Nodes by Name

- [`elementDeclaration(forName:)`](elementdeclaration(forname_)~c4a28a.md) — Returns the DTD node representing an element declaration for a specified element.
- [`attributeDeclaration(forName:elementName:)`](attributedeclaration(forname_elementname_)~ae43a6.md) — Returns the DTD node representing an attribute-list declaration for a given attribute and its element.
- [`entityDeclaration(forName:)`](entitydeclaration(forname_)~e55351.md) — Returns the DTD node representing the entity declaration for a specified entity.
- [`notationDeclaration(forName:)`](notationdeclaration(forname_)~eb9502.md) — Returns the DTD node representing the notation declaration identified by the specified notation name.
