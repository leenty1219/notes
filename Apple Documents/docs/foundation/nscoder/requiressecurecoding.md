---
title: "requiresSecureCoding"
path: /documentation/foundation/nscoder/requiressecurecoding
url: https://developer.apple.com/documentation/foundation/nscoder/requiressecurecoding
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# requiresSecureCoding

*Instance Property*

Indicates whether the archiver requires all archived classes to resist object substitution attacks.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var requiresSecureCoding: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if this coder requires secure coding; [`false`](../../swift/false.md) otherwise.

Secure coders check a set of allowed classes before decoding objects, and all objects must implement the [`NSSecureCoding`](../nssecurecoding.md) protocol.

## See Also

### Related Documentation

- [`allowsKeyedCoding`](allowskeyedcoding.md) — A Boolean value that indicates whether the receiver supports keyed coding of objects.

### Secure Coding

- [`allowedClasses`](allowedclasses.md) — The set of coded classes allowed for secure coding.
