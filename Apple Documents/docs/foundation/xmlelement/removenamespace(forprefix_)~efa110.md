---
title: "removeNamespace(forPrefix:)"
path: /documentation/foundation/xmlelement/removenamespace(forprefix:)
url: https://developer.apple.com/documentation/foundation/xmlelement/removenamespace(forprefix:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# removeNamespace(forPrefix:)

*Instance Method*

Removes a namespace node that is identified by a given prefix.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func removeNamespace(forPrefix name: String)
```

## Parameters

- `name`: A string that is the prefix for a namespace.

## Discussion

The removed XML node object is removed.

## See Also

### Handling Namespaces

- [`addNamespace(_:)`](addnamespace(__)~1c49b5.md) — Adds a namespace node to the receiver.
- [`namespaces`](namespaces.md) — Sets all of the namespace nodes of the receiver at once, replacing any existing namespace nodes.
- [`namespace(forPrefix:)`](namespace(forprefix_)~f79410.md) — Returns the namespace node with a specified prefix.
- [`resolveNamespace(forName:)`](resolvenamespace(forname_)~1bd74f.md) — Returns the namespace node with the prefix matching the given qualified name.
- [`resolvePrefix(forNamespaceURI:)`](resolveprefix(fornamespaceuri_)~2ecd6d.md) — Returns the prefix associated with the specified URI.
