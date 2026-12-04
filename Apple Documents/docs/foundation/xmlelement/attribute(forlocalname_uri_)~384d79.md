---
title: "attribute(forLocalName:uri:)"
path: /documentation/foundation/xmlelement/attribute(forlocalname:uri:)
url: https://developer.apple.com/documentation/foundation/xmlelement/attribute(forlocalname:uri:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# attribute(forLocalName:uri:)

*Instance Method*

Returns the attribute node of the receiver that is identified by a local name and URI.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func attribute(forLocalName localName: String, uri URI: String?) -> XMLNode?
```

## Parameters

- `localName`: A string specifying the local name of an attribute.
- `URI`: A sting identifying the URI associated with an attribute.

## Return Value

An XML node object representing a matching attribute or `nil` if no such node was found.

## See Also

### Handling Attributes

- [`addAttribute(_:)`](addattribute(__)~860f43.md) — Adds an attribute node to the receiver.
- [`attribute(forName:)`](attribute(forname_)~cb024c.md) — Returns the attribute node of the receiver with the specified name.
- [`attributes`](attributes.md) — Sets all attributes of the receiver at once, replacing any existing attribute nodes.
- [`removeAttribute(forName:)`](removeattribute(forname_)~f53c85.md) — Removes an attribute node identified by name.
- [`setAttributesWith(_:)`](setattributeswith(__)~a5f4c3.md) — Sets the attributes of the receiver based on the key-value pairs specified in the passed dictionary.
- [`setAttributesAs(_:)`](setattributesas(__)~2447ca.md) — Sets the attributes of the receiver based on the key-value pairs specified in the passed-in dictionary. *(deprecated)*
