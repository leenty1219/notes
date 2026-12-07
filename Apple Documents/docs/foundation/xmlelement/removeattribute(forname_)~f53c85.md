---
title: "removeAttribute(forName:)"
path: /documentation/foundation/xmlelement/removeattribute(forname:)
url: https://developer.apple.com/documentation/foundation/xmlelement/removeattribute(forname:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# removeAttribute(forName:)

*Instance Method*

Removes an attribute node identified by name.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func removeAttribute(forName name: String)
```

## Parameters

- `name`: A string specifying the name of an attribute.

## See Also

### Handling Attributes

- [`addAttribute(_:)`](addattribute(__)~860f43.md) — Adds an attribute node to the receiver.
- [`attribute(forName:)`](attribute(forname_)~cb024c.md) — Returns the attribute node of the receiver with the specified name.
- [`attribute(forLocalName:uri:)`](attribute(forlocalname_uri_)~384d79.md) — Returns the attribute node of the receiver that is identified by a local name and URI.
- [`attributes`](attributes.md) — Sets all attributes of the receiver at once, replacing any existing attribute nodes.
- [`setAttributesWith(_:)`](setattributeswith(__)~a5f4c3.md) — Sets the attributes of the receiver based on the key-value pairs specified in the passed dictionary.
- [`setAttributesAs(_:)`](setattributesas(__)~2447ca.md) — Sets the attributes of the receiver based on the key-value pairs specified in the passed-in dictionary. *(deprecated)*
