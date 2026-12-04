---
title: "addAttribute(_:)"
path: /documentation/foundation/xmlelement/addattribute(_:)
url: https://developer.apple.com/documentation/foundation/xmlelement/addattribute(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# addAttribute(_:)

*Instance Method*

Adds an attribute node to the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func addAttribute(_ attribute: XMLNode)
```

## Parameters

- `attribute`: An XML node object representing an attribute. If the receiver already has an attribute with the same name, `anAttribute` replaces the old attribute.

## Discussion

The order of multiple attributes is preserved if the `NSXMLPreserveAttributeOrder` option is specified when the element is created.

## See Also

### Handling Attributes

- [`attribute(forName:)`](attribute(forname_)~cb024c.md) — Returns the attribute node of the receiver with the specified name.
- [`attribute(forLocalName:uri:)`](attribute(forlocalname_uri_)~384d79.md) — Returns the attribute node of the receiver that is identified by a local name and URI.
- [`attributes`](attributes.md) — Sets all attributes of the receiver at once, replacing any existing attribute nodes.
- [`removeAttribute(forName:)`](removeattribute(forname_)~f53c85.md) — Removes an attribute node identified by name.
- [`setAttributesWith(_:)`](setattributeswith(__)~a5f4c3.md) — Sets the attributes of the receiver based on the key-value pairs specified in the passed dictionary.
- [`setAttributesAs(_:)`](setattributesas(__)~2447ca.md) — Sets the attributes of the receiver based on the key-value pairs specified in the passed-in dictionary. *(deprecated)*
