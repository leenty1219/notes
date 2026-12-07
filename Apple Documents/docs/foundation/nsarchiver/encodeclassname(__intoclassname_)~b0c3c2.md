---
title: "encodeClassName(_:intoClassName:)"
path: /documentation/foundation/nsarchiver/encodeclassname(_:intoclassname:)
url: https://developer.apple.com/documentation/foundation/nsarchiver/encodeclassname(_:intoclassname:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# encodeClassName(_:intoClassName:)

*Instance Method*

Encodes a substitute name for the class with a given true name.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
func encodeClassName(_ trueName: String, intoClassName inArchiveName: String)
```

## Parameters

- `trueName`: The real name of a class in the object graph being archived.
- `inArchiveName`: The name of the class to use in the archive in place of `trueName`.

## Discussion

Any subsequently encountered objects of class `trueName` are archived as instances of class `inArchiveName`. It is safest not to invoke this method during the archiving process (that is, within an [`encode(with:)`](../nscoding/encode(with_)~108736.md) method). Instead, invoke it before [`encodeRootObject(_:)`](encoderootobject(__)~7aa60e.md).

## See Also

### Substituting classes or objects

- [`classNameEncoded(forTrueClassName:)`](classnameencoded(fortrueclassname_)~ba4e1d.md) — Returns the name of the class used to archive instances of the class with a given true name. *(deprecated)*
- [`replace(_:with:)`](replace(__with_)~b329c7.md) — Causes the receiver to treat subsequent requests to encode a given object as though they were requests to encode another given object. *(deprecated)*
