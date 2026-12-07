---
title: "addNamespace(_:)"
path: /documentation/foundation/xmlelement/addnamespace(_:)
url: https://developer.apple.com/documentation/foundation/xmlelement/addnamespace(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# addNamespace(_:)

*Instance Method*

Adds a namespace node to the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func addNamespace(_ aNamespace: XMLNode)
```

## Parameters

- `aNamespace`: An XML node object of kind [`XMLNode.Kind.namespace`](../xmlnode/kind-swift.enum/namespace.md). If the receiver already has a namespace with the same name, `aNamespace` is not added.

## See Also

### Handling Namespaces

- [`namespaces`](namespaces.md) — Sets all of the namespace nodes of the receiver at once, replacing any existing namespace nodes.
- [`namespace(forPrefix:)`](namespace(forprefix_)~f79410.md) — Returns the namespace node with a specified prefix.
- [`removeNamespace(forPrefix:)`](removenamespace(forprefix_)~efa110.md) — Removes a namespace node that is identified by a given prefix.
- [`resolveNamespace(forName:)`](resolvenamespace(forname_)~1bd74f.md) — Returns the namespace node with the prefix matching the given qualified name.
- [`resolvePrefix(forNamespaceURI:)`](resolveprefix(fornamespaceuri_)~2ecd6d.md) — Returns the prefix associated with the specified URI.
