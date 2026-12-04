---
title: "shouldReportNamespacePrefixes"
path: /documentation/foundation/xmlparser/shouldreportnamespaceprefixes
url: https://developer.apple.com/documentation/foundation/xmlparser/shouldreportnamespaceprefixes
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# shouldReportNamespacePrefixes

*Instance Property*

A Boolean value that determines whether the parser reports the prefixes indicating the scope of namespace declarations.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var shouldReportNamespacePrefixes: Bool { get set }
```

## Discussion

[`true`](../../swift/true.md) if the parser reports the scope of namespace declarations, [`false`](../../swift/false.md) otherwise. The default value is [`false`](../../swift/false.md).

The parser reports prefixes with the delegate methods [`parser(_:didStartMappingPrefix:toURI:)`](../xmlparserdelegate/parser(__didstartmappingprefix_touri_)~aa85d2.md) and [`parser(_:didEndMappingPrefix:)`](../xmlparserdelegate/parser(__didendmappingprefix_)~b83f84.md).

## See Also

### Managing Parser Behavior

- [`shouldProcessNamespaces`](shouldprocessnamespaces.md) — A Boolean value that determines whether the parser reports the namespaces and qualified names of elements.
- [`shouldResolveExternalEntities`](shouldresolveexternalentities.md) — A Boolean value that determines whether the parser reports declarations of external entities.
