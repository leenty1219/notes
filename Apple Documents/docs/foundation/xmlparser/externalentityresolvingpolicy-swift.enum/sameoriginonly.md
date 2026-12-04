---
title: "XMLParser.ExternalEntityResolvingPolicy.sameOriginOnly"
path: /documentation/foundation/xmlparser/externalentityresolvingpolicy-swift.enum/sameoriginonly
url: https://developer.apple.com/documentation/foundation/xmlparser/externalentityresolvingpolicy-swift.enum/sameoriginonly
kind: case
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# XMLParser.ExternalEntityResolvingPolicy.sameOriginOnly

*Case*

The parser resolves external entities only from the same origin as the original URL. Only applies to `NSXMLParser` instances initialized with `-initWithContentsOfURL:`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case sameOriginOnly
```

## See Also

### Constants

- [`XMLParser.ExternalEntityResolvingPolicy.always`](always.md) — The parser always resolves external entities.
- [`XMLParser.ExternalEntityResolvingPolicy.never`](never.md) — The parser should never resolve external entities.
- [`XMLParser.ExternalEntityResolvingPolicy.noNetwork`](nonetwork.md) — The parser resolves external entities but does not load them over the network.
- [`XMLParser.ExternalEntityResolvingPolicy.always`](always.md) — The parser always resolves external entities.
- [`XMLParser.ExternalEntityResolvingPolicy.never`](never.md) — The parser should never resolve external entities.
- [`XMLParser.ExternalEntityResolvingPolicy.noNetwork`](nonetwork.md) — The parser resolves external entities but does not load them over the network.
