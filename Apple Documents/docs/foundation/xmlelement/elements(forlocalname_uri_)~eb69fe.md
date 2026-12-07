---
title: "elements(forLocalName:uri:)"
path: /documentation/foundation/xmlelement/elements(forlocalname:uri:)
url: https://developer.apple.com/documentation/foundation/xmlelement/elements(forlocalname:uri:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# elements(forLocalName:uri:)

*Instance Method*

Returns the child element nodes (as `NSXMLElement` objects) of the receiver that are matched with the specified local name and URI.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func elements(forLocalName localName: String, uri URI: String?) -> [XMLElement]
```

## Parameters

- `localName`: A string specifying a local name of an element.
- `URI`: A string specifying a URI associated with an element.

## Return Value

An array of `NSXMLElement` objects or an empty array if no matching children could be found.

## See Also

### Obtaining Child Elements

- [`elements(forName:)`](elements(forname_)~5dac64.md) — Returns the child element nodes (as `NSXMLElement` objects) of the receiver that have a specified name.
