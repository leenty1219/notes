---
title: "shouldResolveExternalEntities"
path: /documentation/foundation/xmlparser/shouldresolveexternalentities
url: https://developer.apple.com/documentation/foundation/xmlparser/shouldresolveexternalentities
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# shouldResolveExternalEntities

*Instance Property*

A Boolean value that determines whether the parser reports declarations of external entities.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var shouldResolveExternalEntities: Bool { get set }
```

## Discussion

[`true`](../../swift/true.md) if the parser reports declarations of external entities, [`false`](../../swift/false.md) otherwise. The default value is [`false`](../../swift/false.md). If you set this property to [`true`](../../swift/true.md), you may cause other I/O operations, either network-based or disk-based, to load the external DTD.

The parser reports declarations of external entities with the delegate method [`parser(_:foundExternalEntityDeclarationWithName:publicID:systemID:)`](../xmlparserdelegate/parser(__foundexternalentitydeclarationwithname_publicid_systemid_)~a9745a.md).

## See Also

### Managing Parser Behavior

- [`shouldProcessNamespaces`](shouldprocessnamespaces.md) — A Boolean value that determines whether the parser reports the namespaces and qualified names of elements.
- [`shouldReportNamespacePrefixes`](shouldreportnamespaceprefixes.md) — A Boolean value that determines whether the parser reports the prefixes indicating the scope of namespace declarations.
