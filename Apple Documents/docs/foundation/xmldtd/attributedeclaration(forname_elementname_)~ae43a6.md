---
title: "attributeDeclaration(forName:elementName:)"
path: /documentation/foundation/xmldtd/attributedeclaration(forname:elementname:)
url: https://developer.apple.com/documentation/foundation/xmldtd/attributedeclaration(forname:elementname:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# attributeDeclaration(forName:elementName:)

*Instance Method*

Returns the DTD node representing an attribute-list declaration for a given attribute and its element.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func attributeDeclaration(forName name: String, elementName: String) -> XMLDTDNode?
```

## Parameters

- `name`: A string object identifying the name of an attribute.
- `elementName`: A string object identifying the name of an element.

## Return Value

An autoreleased [`XMLDTDNode`](../xmldtdnode.md) object, or `nil` if there is no matching attribute-list declaration.

## Discussion

For example, in the attribute-list declaration:

```objc
<!ATTLIST person idnum CDATA "0000">
```

“idnum” would correspond to `attrName` and “person” would correspond to `elementName`.

## See Also

### Getting DTD Nodes by Name

- [`predefinedEntityDeclaration(forName:)`](predefinedentitydeclaration(forname_)~04bcc8.md) — Returns a DTD node representing the predefined entity declaration with the specified name.
- [`elementDeclaration(forName:)`](elementdeclaration(forname_)~c4a28a.md) — Returns the DTD node representing an element declaration for a specified element.
- [`entityDeclaration(forName:)`](entitydeclaration(forname_)~e55351.md) — Returns the DTD node representing the entity declaration for a specified entity.
- [`notationDeclaration(forName:)`](notationdeclaration(forname_)~eb9502.md) — Returns the DTD node representing the notation declaration identified by the specified notation name.
