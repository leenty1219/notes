---
title: "namespace(forPrefix:)"
path: /documentation/foundation/xmlelement/namespace(forprefix:)
url: https://developer.apple.com/documentation/foundation/xmlelement/namespace(forprefix:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# namespace(forPrefix:)

*Instance Method*

Returns the namespace node with a specified prefix.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func namespace(forPrefix name: String) -> XMLNode?
```

## Parameters

- `name`: A string specifying a namespace prefix.

## Return Value

An [`XMLNode`](../xmlnode.md) object of kind [`XMLNode.Kind.namespace`](../xmlnode/kind-swift.enum/namespace.md) or `nil` if there is no namespace node with that prefix.

## See Also

### Handling Namespaces

- [`addNamespace(_:)`](addnamespace(__)~1c49b5.md) — Adds a namespace node to the receiver.
- [`namespaces`](namespaces.md) — Sets all of the namespace nodes of the receiver at once, replacing any existing namespace nodes.
- [`removeNamespace(forPrefix:)`](removenamespace(forprefix_)~efa110.md) — Removes a namespace node that is identified by a given prefix.
- [`resolveNamespace(forName:)`](resolvenamespace(forname_)~1bd74f.md) — Returns the namespace node with the prefix matching the given qualified name.
- [`resolvePrefix(forNamespaceURI:)`](resolveprefix(fornamespaceuri_)~2ecd6d.md) — Returns the prefix associated with the specified URI.
