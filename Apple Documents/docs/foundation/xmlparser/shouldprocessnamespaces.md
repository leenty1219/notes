---
title: "shouldProcessNamespaces"
path: /documentation/foundation/xmlparser/shouldprocessnamespaces
url: https://developer.apple.com/documentation/foundation/xmlparser/shouldprocessnamespaces
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# shouldProcessNamespaces

*Instance Property*

A Boolean value that determines whether the parser reports the namespaces and qualified names of elements.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var shouldProcessNamespaces: Bool { get set }
```

## Discussion

[`true`](../../swift/true.md) if the parser reports namespace and qualified name, [`false`](../../swift/false.md) otherwise.

The parser reports element names with the delegate methods [`parser(_:didStartElement:namespaceURI:qualifiedName:attributes:)`](../xmlparserdelegate/parser(__didstartelement_namespaceuri_qualifiedname_attributes_)~26c8f2.md) and [`parser(_:didEndElement:namespaceURI:qualifiedName:)`](../xmlparserdelegate/parser(__didendelement_namespaceuri_qualifiedname_)~000901.md).

## See Also

### Managing Parser Behavior

- [`shouldReportNamespacePrefixes`](shouldreportnamespaceprefixes.md) — A Boolean value that determines whether the parser reports the prefixes indicating the scope of namespace declarations.
- [`shouldResolveExternalEntities`](shouldresolveexternalentities.md) — A Boolean value that determines whether the parser reports declarations of external entities.
