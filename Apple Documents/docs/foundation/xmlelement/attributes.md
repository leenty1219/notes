---
title: "attributes"
path: /documentation/foundation/xmlelement/attributes
url: https://developer.apple.com/documentation/foundation/xmlelement/attributes
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# attributes

*Instance Property*

Sets all attributes of the receiver at once, replacing any existing attribute nodes.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var attributes: [XMLNode]? { get set }
```

## Parameters

- `attributes`: An array of [`XMLNode`](../xmlnode.md) objects of kind [`XMLNode.Kind.attribute`](../xmlnode/kind-swift.enum/attribute.md). If there are attribute nodes with the same name, the first attribute with that name is used. Send this message with `attributes` as `nil` to remove all attributes.

## Discussion

To set attributes in an element node using an [`NSDictionary`](../nsdictionary.md) object as the input parameter, see [`setAttributesWith(_:)`](setattributeswith(__)~a5f4c3.md).

## See Also

### Handling Attributes

- [`addAttribute(_:)`](addattribute(__)~860f43.md) — Adds an attribute node to the receiver.
- [`attribute(forName:)`](attribute(forname_)~cb024c.md) — Returns the attribute node of the receiver with the specified name.
- [`attribute(forLocalName:uri:)`](attribute(forlocalname_uri_)~384d79.md) — Returns the attribute node of the receiver that is identified by a local name and URI.
- [`removeAttribute(forName:)`](removeattribute(forname_)~f53c85.md) — Removes an attribute node identified by name.
- [`setAttributesWith(_:)`](setattributeswith(__)~a5f4c3.md) — Sets the attributes of the receiver based on the key-value pairs specified in the passed dictionary.
- [`setAttributesAs(_:)`](setattributesas(__)~2447ca.md) — Sets the attributes of the receiver based on the key-value pairs specified in the passed-in dictionary. *(deprecated)*
