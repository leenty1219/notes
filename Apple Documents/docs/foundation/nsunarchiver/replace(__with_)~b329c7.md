---
title: "replace(_:with:)"
path: /documentation/foundation/nsunarchiver/replace(_:with:)
url: https://developer.apple.com/documentation/foundation/nsunarchiver/replace(_:with:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# replace(_:with:)

*Instance Method*

Causes the receiver to substitute one given object for another whenever the latter is extracted from the archive.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
func replace(_ object: Any, with newObject: Any)
```

## Parameters

- `object`: The archived object to replace.
- `newObject`: The object with which to replace `object`.

## Discussion

`newObject` can be of a different class from object, and the class mappings set by [`classNameDecoded(forArchiveClassName:)`](classnamedecoded(forarchiveclassname_)-swift.type.method~5031d2.md) and [`decodeClassName(_:asClassName:)`](decodeclassname(__asclassname_)-swift.method~1229b6.md) are ignored.

## See Also

### Substituting classes or objects

- [`classNameDecoded(forArchiveClassName:)`](classnamedecoded(forarchiveclassname_)-swift.type.method~5031d2.md) — Returns the name of the class used when instantiating objects whose ostensible class, according to the archived data, is a given name. *(deprecated)*
- [`decodeClassName(_:asClassName:)`](decodeclassname(__asclassname_)-swift.type.method~1bac77.md) — Instructs instances of `NSUnarchiver` to use the class with a given name when instantiating objects whose ostensible class, according to the archived data, is another given name. *(deprecated)*
- [`classNameDecoded(forArchiveClassName:)`](classnamedecoded(forarchiveclassname_)-swift.method~b2be46.md) — Returns the name of the class that will be used when instantiating objects whose ostensible class, according to the archived data, is a given name. *(deprecated)*
- [`decodeClassName(_:asClassName:)`](decodeclassname(__asclassname_)-swift.method~1229b6.md) — Instructs the receiver to use the class with a given name when instantiating objects whose ostensible class, according to the archived data, is another given name. *(deprecated)*
