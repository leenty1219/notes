---
title: "init(requiringSecureCoding:)"
path: /documentation/foundation/nskeyedarchiver/init(requiringsecurecoding:)
url: https://developer.apple.com/documentation/foundation/nskeyedarchiver/init(requiringsecurecoding:)
kind: init
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# init(requiringSecureCoding:)

*Initializer*

Creates an archiver to encode data, and optionally disables secure coding.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
init(requiringSecureCoding requiresSecureCoding: Bool)
```

## Parameters

- `requiresSecureCoding`: A Boolean value indicating whether all encoded objects must conform to [`NSSecureCoding`](../nssecurecoding.md).

## Discussion

To prevent the possibility of encoding an object that [`NSKeyedUnarchiver`](../nskeyedunarchiver.md) can’t decode, set `requiresSecureCoding` to [`true`](../../swift/true.md) whenever possible. This ensures that all encoded objects conform to [`NSSecureCoding`](../nssecurecoding.md).

> **Note**
>
>  Enabling secure coding doesn’t change the output format of the archive. This means that you can encode archives with secure coding enabled, and decode them later with secure coding disabled.

## See Also

### Related Documentation

- [`requiresSecureCoding`](requiressecurecoding.md) — Indicates whether the archiver requires all archived classes to resist object substitution attacks.

### Creating a Keyed Archiver

- [`init()`](init().md) — Initializes an archiver to encode data. *(deprecated)*
- [`init(forWritingWith:)`](init(forwritingwith_)~5047bd.md) — Initializes an archiver to encode data into a given a mutable-data object. *(deprecated)*
