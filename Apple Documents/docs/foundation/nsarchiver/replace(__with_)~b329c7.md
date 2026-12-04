---
title: "replace(_:with:)"
path: /documentation/foundation/nsarchiver/replace(_:with:)
url: https://developer.apple.com/documentation/foundation/nsarchiver/replace(_:with:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# replace(_:with:)

*Instance Method*

Causes the receiver to treat subsequent requests to encode a given object as though they were requests to encode another given object.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
func replace(_ object: Any, with newObject: Any)
```

## Parameters

- `object`: An object in the object graph being archived.
- `newObject`: The object with which to replace `object` in the archive.

## Discussion

Both `object` and `newObject` must be valid objects.

## See Also

### Substituting classes or objects

- [`classNameEncoded(forTrueClassName:)`](classnameencoded(fortrueclassname_)~ba4e1d.md) — Returns the name of the class used to archive instances of the class with a given true name. *(deprecated)*
- [`encodeClassName(_:intoClassName:)`](encodeclassname(__intoclassname_)~b0c3c2.md) — Encodes a substitute name for the class with a given true name. *(deprecated)*
