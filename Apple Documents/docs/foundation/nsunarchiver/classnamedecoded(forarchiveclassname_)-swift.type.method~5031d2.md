---
title: "classNameDecoded(forArchiveClassName:)"
path: /documentation/foundation/nsunarchiver/classnamedecoded(forarchiveclassname:)-swift.type.method
url: https://developer.apple.com/documentation/foundation/nsunarchiver/classnamedecoded(forarchiveclassname:)-swift.type.method
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# classNameDecoded(forArchiveClassName:)

*Type Method*

Returns the name of the class used when instantiating objects whose ostensible class, according to the archived data, is a given name.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
class func classNameDecoded(forArchiveClassName inArchiveName: String) -> String
```

## Parameters

- `inArchiveName`: The name of a class.

## Return Value

The name of the class used when instantiating objects whose ostensible class, according to the archived data, is `nameInArchive`. Returns `nameInArchive` if no substitute name has been specified using the class method (not the instance method) [`decodeClassName(_:asClassName:)`](decodeclassname(__asclassname_)-swift.type.method~1bac77.md).

## Discussion

Note that each individual instance of `NSUnarchiver` can be given its own class name mappings by invoking the instance method [`decodeClassName(_:asClassName:)`](decodeclassname(__asclassname_)-swift.method~1229b6.md). The `NSUnarchiver` class has no information about these instance-specific mappings, however, so they don’t affect the return value of [`classNameDecoded(forArchiveClassName:)`](classnamedecoded(forarchiveclassname_)-swift.type.method~5031d2.md).

## See Also

### Substituting classes or objects

- [`decodeClassName(_:asClassName:)`](decodeclassname(__asclassname_)-swift.type.method~1bac77.md) — Instructs instances of `NSUnarchiver` to use the class with a given name when instantiating objects whose ostensible class, according to the archived data, is another given name. *(deprecated)*
- [`classNameDecoded(forArchiveClassName:)`](classnamedecoded(forarchiveclassname_)-swift.method~b2be46.md) — Returns the name of the class that will be used when instantiating objects whose ostensible class, according to the archived data, is a given name. *(deprecated)*
- [`decodeClassName(_:asClassName:)`](decodeclassname(__asclassname_)-swift.method~1229b6.md) — Instructs the receiver to use the class with a given name when instantiating objects whose ostensible class, according to the archived data, is another given name. *(deprecated)*
- [`replace(_:with:)`](replace(__with_)~b329c7.md) — Causes the receiver to substitute one given object for another whenever the latter is extracted from the archive. *(deprecated)*
