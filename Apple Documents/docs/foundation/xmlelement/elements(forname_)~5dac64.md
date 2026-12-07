---
title: "elements(forName:)"
path: /documentation/foundation/xmlelement/elements(forname:)
url: https://developer.apple.com/documentation/foundation/xmlelement/elements(forname:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# elements(forName:)

*Instance Method*

Returns the child element nodes (as `NSXMLElement` objects) of the receiver that have a specified name.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func elements(forName name: String) -> [XMLElement]
```

## Parameters

- `name`: A string specifying the name of the child element nodes to find and return. If `name` is a qualified name, then this method invokes [`elements(forLocalName:uri:)`](elements(forlocalname_uri_)~eb69fe.md) with the URI parameter set to the URI associated with the prefix. Otherwise comparison is based on string equality of the qualified or non-qualified name.

## Return Value

An array of of `NSXMLElement` objects or an empty array if no matching children can be found.

## See Also

### Obtaining Child Elements

- [`elements(forLocalName:uri:)`](elements(forlocalname_uri_)~eb69fe.md) — Returns the child element nodes (as `NSXMLElement` objects) of the receiver that are matched with the specified local name and URI.
