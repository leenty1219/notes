---
title: "resolvePrefix(forNamespaceURI:)"
path: /documentation/foundation/xmlelement/resolveprefix(fornamespaceuri:)
url: https://developer.apple.com/documentation/foundation/xmlelement/resolveprefix(fornamespaceuri:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# resolvePrefix(forNamespaceURI:)

*Instance Method*

Returns the prefix associated with the specified URI.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func resolvePrefix(forNamespaceURI namespaceURI: String) -> String?
```

## Parameters

- `namespaceURI`: A string identifying the URI associated with the namespace.

## Return Value

A string that is the matching prefix or `nil` if it finds no matching prefix.

## Discussion

The method looks in the entire namespace chain for the URI.

## See Also

### Handling Namespaces

- [`addNamespace(_:)`](addnamespace(__)~1c49b5.md) — Adds a namespace node to the receiver.
- [`namespaces`](namespaces.md) — Sets all of the namespace nodes of the receiver at once, replacing any existing namespace nodes.
- [`namespace(forPrefix:)`](namespace(forprefix_)~f79410.md) — Returns the namespace node with a specified prefix.
- [`removeNamespace(forPrefix:)`](removenamespace(forprefix_)~efa110.md) — Removes a namespace node that is identified by a given prefix.
- [`resolveNamespace(forName:)`](resolvenamespace(forname_)~1bd74f.md) — Returns the namespace node with the prefix matching the given qualified name.
