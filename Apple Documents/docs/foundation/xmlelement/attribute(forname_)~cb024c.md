---
title: "attribute(forName:)"
path: /documentation/foundation/xmlelement/attribute(forname:)
url: https://developer.apple.com/documentation/foundation/xmlelement/attribute(forname:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# attribute(forName:)

*Instance Method*

Returns the attribute node of the receiver with the specified name.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func attribute(forName name: String) -> XMLNode?
```

## Parameters

- `name`: A string specifying the name of an attribute.

## Return Value

An XML node object representing a matching attribute or `nil` if no such node was found.

## Discussion

If `name` is a qualified name, then this method invokes [`attribute(forLocalName:uri:)`](attribute(forlocalname_uri_)~384d79.md) with the URI parameter set to the URI associated with the prefix. Otherwise comparison is based on string equality of the qualified or non-qualified name.

## See Also

### Handling Attributes

- [`addAttribute(_:)`](addattribute(__)~860f43.md) — Adds an attribute node to the receiver.
- [`attribute(forLocalName:uri:)`](attribute(forlocalname_uri_)~384d79.md) — Returns the attribute node of the receiver that is identified by a local name and URI.
- [`attributes`](attributes.md) — Sets all attributes of the receiver at once, replacing any existing attribute nodes.
- [`removeAttribute(forName:)`](removeattribute(forname_)~f53c85.md) — Removes an attribute node identified by name.
- [`setAttributesWith(_:)`](setattributeswith(__)~a5f4c3.md) — Sets the attributes of the receiver based on the key-value pairs specified in the passed dictionary.
- [`setAttributesAs(_:)`](setattributesas(__)~2447ca.md) — Sets the attributes of the receiver based on the key-value pairs specified in the passed-in dictionary. *(deprecated)*
