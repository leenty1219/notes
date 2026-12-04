---
title: "allowedClasses"
path: /documentation/foundation/nscoder/allowedclasses
url: https://developer.apple.com/documentation/foundation/nscoder/allowedclasses
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# allowedClasses

*Instance Property*

The set of coded classes allowed for secure coding.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var allowedClasses: Set<AnyHashable>? { get }
```

## Discussion

Secure coders check this set of allowed classes before decoding objects, and all objects must implement the [`NSSecureCoding`](../nssecurecoding.md) protocol.

## See Also

### Secure Coding

- [`requiresSecureCoding`](requiressecurecoding.md) — Indicates whether the archiver requires all archived classes to resist object substitution attacks.
