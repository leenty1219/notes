---
title: "namespaces"
path: /documentation/foundation/xmlelement/namespaces
url: https://developer.apple.com/documentation/foundation/xmlelement/namespaces
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# namespaces

*Instance Property*

Sets all of the namespace nodes of the receiver at once, replacing any existing namespace nodes.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var namespaces: [XMLNode]? { get set }
```

## Parameters

- `namespaces`: An array of [`XMLNode`](../xmlnode.md) objects of kind [`XMLNode.Kind.namespace`](../xmlnode/kind-swift.enum/namespace.md).  If there are namespace nodes with the same prefix, the first attribute with that prefix is used. Send this message with `namespaces` as `nil` to remove all namespace nodes.

## See Also

### Handling Namespaces

- [`addNamespace(_:)`](addnamespace(__)~1c49b5.md) — Adds a namespace node to the receiver.
- [`namespace(forPrefix:)`](namespace(forprefix_)~f79410.md) — Returns the namespace node with a specified prefix.
- [`removeNamespace(forPrefix:)`](removenamespace(forprefix_)~efa110.md) — Removes a namespace node that is identified by a given prefix.
- [`resolveNamespace(forName:)`](resolvenamespace(forname_)~1bd74f.md) — Returns the namespace node with the prefix matching the given qualified name.
- [`resolvePrefix(forNamespaceURI:)`](resolveprefix(fornamespaceuri_)~2ecd6d.md) — Returns the prefix associated with the specified URI.
