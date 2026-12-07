---
title: "XMLParser.ExternalEntityResolvingPolicy"
path: /documentation/foundation/xmlparser/externalentityresolvingpolicy-swift.enum
url: https://developer.apple.com/documentation/foundation/xmlparser/externalentityresolvingpolicy-swift.enum
kind: enum
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# XMLParser.ExternalEntityResolvingPolicy

*Enumeration*

Defines the external entity resolving policy used by an `NSXMLParser` instance.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum ExternalEntityResolvingPolicy
```

## Topics

### Constants

- [`XMLParser.ExternalEntityResolvingPolicy.always`](externalentityresolvingpolicy-swift.enum/always.md) — The parser always resolves external entities.
- [`XMLParser.ExternalEntityResolvingPolicy.never`](externalentityresolvingpolicy-swift.enum/never.md) — The parser should never resolve external entities.
- [`XMLParser.ExternalEntityResolvingPolicy.noNetwork`](externalentityresolvingpolicy-swift.enum/nonetwork.md) — The parser resolves external entities but does not load them over the network.
- [`XMLParser.ExternalEntityResolvingPolicy.sameOriginOnly`](externalentityresolvingpolicy-swift.enum/sameoriginonly.md) — The parser resolves external entities only from the same origin as the original URL. Only applies to `NSXMLParser` instances initialized with `-initWithContentsOfURL:`.
- [`XMLParser.ExternalEntityResolvingPolicy.always`](externalentityresolvingpolicy-swift.enum/always.md) — The parser always resolves external entities.
- [`XMLParser.ExternalEntityResolvingPolicy.never`](externalentityresolvingpolicy-swift.enum/never.md) — The parser should never resolve external entities.
- [`XMLParser.ExternalEntityResolvingPolicy.noNetwork`](externalentityresolvingpolicy-swift.enum/nonetwork.md) — The parser resolves external entities but does not load them over the network.
- [`XMLParser.ExternalEntityResolvingPolicy.sameOriginOnly`](externalentityresolvingpolicy-swift.enum/sameoriginonly.md) — The parser resolves external entities only from the same origin as the original URL. Only applies to `NSXMLParser` instances initialized with `-initWithContentsOfURL:`.

### Initializers

- [`init(rawValue:)`](externalentityresolvingpolicy-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`errorDomain`](errordomain.md) — Indicates an error in XML parsing.
- [`XMLParser.ErrorCode`](errorcode.md) — The following error codes are defined by `NSXMLParser`. For error codes not listed here, see the `<libxml/xmlerror.h>` header file.
