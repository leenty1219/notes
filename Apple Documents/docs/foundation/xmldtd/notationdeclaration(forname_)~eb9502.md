---
title: "notationDeclaration(forName:)"
path: /documentation/foundation/xmldtd/notationdeclaration(forname:)
url: https://developer.apple.com/documentation/foundation/xmldtd/notationdeclaration(forname:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# notationDeclaration(forName:)

*Instance Method*

Returns the DTD node representing the notation declaration identified by the specified notation name.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func notationDeclaration(forName name: String) -> XMLDTDNode?
```

## Parameters

- `name`: A string that is the name of a notation.

## Return Value

An autoreleased [`XMLDTDNode`](../xmldtdnode.md) object, or `nil` if there is no match.

## See Also

### Getting DTD Nodes by Name

- [`predefinedEntityDeclaration(forName:)`](predefinedentitydeclaration(forname_)~04bcc8.md) — Returns a DTD node representing the predefined entity declaration with the specified name.
- [`elementDeclaration(forName:)`](elementdeclaration(forname_)~c4a28a.md) — Returns the DTD node representing an element declaration for a specified element.
- [`attributeDeclaration(forName:elementName:)`](attributedeclaration(forname_elementname_)~ae43a6.md) — Returns the DTD node representing an attribute-list declaration for a given attribute and its element.
- [`entityDeclaration(forName:)`](entitydeclaration(forname_)~e55351.md) — Returns the DTD node representing the entity declaration for a specified entity.
