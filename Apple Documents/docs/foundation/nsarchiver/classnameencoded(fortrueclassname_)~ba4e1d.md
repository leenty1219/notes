---
title: "classNameEncoded(forTrueClassName:)"
path: /documentation/foundation/nsarchiver/classnameencoded(fortrueclassname:)
url: https://developer.apple.com/documentation/foundation/nsarchiver/classnameencoded(fortrueclassname:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# classNameEncoded(forTrueClassName:)

*Instance Method*

Returns the name of the class used to archive instances of the class with a given true name.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
func classNameEncoded(forTrueClassName trueName: String) -> String?
```

## Parameters

- `trueName`: The real name of an encoded class.

## Return Value

The name of the class used to archive instances of the class `trueName`.

## See Also

### Substituting classes or objects

- [`encodeClassName(_:intoClassName:)`](encodeclassname(__intoclassname_)~b0c3c2.md) — Encodes a substitute name for the class with a given true name. *(deprecated)*
- [`replace(_:with:)`](replace(__with_)~b329c7.md) — Causes the receiver to treat subsequent requests to encode a given object as though they were requests to encode another given object. *(deprecated)*
