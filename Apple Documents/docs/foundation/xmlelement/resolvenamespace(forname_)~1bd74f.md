---
title: "resolveNamespace(forName:)"
path: /documentation/foundation/xmlelement/resolvenamespace(forname:)
url: https://developer.apple.com/documentation/foundation/xmlelement/resolvenamespace(forname:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# resolveNamespace(forName:)

*Instance Method*

Returns the namespace node with the prefix matching the given qualified name.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func resolveNamespace(forName name: String) -> XMLNode?
```

## Parameters

- `name`: A string that is the qualified name for a namespace (a qualified name is prefix plus local name).

## Return Value

An [`XMLNode`](../xmlnode.md) object of kind [`XMLNode.Kind.namespace`](../xmlnode/kind-swift.enum/namespace.md) or `nil` if there is no matching namespace node.

## Discussion

The method looks in the entire namespace chain for the prefix.

## See Also

### Handling Namespaces

- [`addNamespace(_:)`](addnamespace(__)~1c49b5.md) — Adds a namespace node to the receiver.
- [`namespaces`](namespaces.md) — Sets all of the namespace nodes of the receiver at once, replacing any existing namespace nodes.
- [`namespace(forPrefix:)`](namespace(forprefix_)~f79410.md) — Returns the namespace node with a specified prefix.
- [`removeNamespace(forPrefix:)`](removenamespace(forprefix_)~efa110.md) — Removes a namespace node that is identified by a given prefix.
- [`resolvePrefix(forNamespaceURI:)`](resolveprefix(fornamespaceuri_)~2ecd6d.md) — Returns the prefix associated with the specified URI.
