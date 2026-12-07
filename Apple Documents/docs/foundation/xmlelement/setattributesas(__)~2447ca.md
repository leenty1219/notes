---
title: "setAttributesAs(_:)"
path: /documentation/foundation/xmlelement/setattributesas(_:)
url: https://developer.apple.com/documentation/foundation/xmlelement/setattributesas(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2)"
---

# setAttributesAs(_:)

*Instance Method*

Sets the attributes of the receiver based on the key-value pairs specified in the passed-in dictionary.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2)

```swift
func setAttributesAs(_ attributes: [AnyHashable : Any])
```

## Parameters

- `attributes`: A dictionary of key-value pairs where the attribute name is the key and the object value of the attribute is the dictionary value.

## Discussion

The method uses these names and object values to create [`XMLNode`](../xmlnode.md) objects of kind [`XMLNode.Kind.attribute`](../xmlnode/kind-swift.enum/attribute.md). Existing attributes are not removed.

## See Also

### Handling Attributes

- [`addAttribute(_:)`](addattribute(__)~860f43.md) — Adds an attribute node to the receiver.
- [`attribute(forName:)`](attribute(forname_)~cb024c.md) — Returns the attribute node of the receiver with the specified name.
- [`attribute(forLocalName:uri:)`](attribute(forlocalname_uri_)~384d79.md) — Returns the attribute node of the receiver that is identified by a local name and URI.
- [`attributes`](attributes.md) — Sets all attributes of the receiver at once, replacing any existing attribute nodes.
- [`removeAttribute(forName:)`](removeattribute(forname_)~f53c85.md) — Removes an attribute node identified by name.
- [`setAttributesWith(_:)`](setattributeswith(__)~a5f4c3.md) — Sets the attributes of the receiver based on the key-value pairs specified in the passed dictionary.
