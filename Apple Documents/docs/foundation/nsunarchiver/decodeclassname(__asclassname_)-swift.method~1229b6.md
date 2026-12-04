---
title: "decodeClassName(_:asClassName:)"
path: /documentation/foundation/nsunarchiver/decodeclassname(_:asclassname:)-swift.method
url: https://developer.apple.com/documentation/foundation/nsunarchiver/decodeclassname(_:asclassname:)-swift.method
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# decodeClassName(_:asClassName:)

*Instance Method*

Instructs the receiver to use the class with a given name when instantiating objects whose ostensible class, according to the archived data, is another given name.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
func decodeClassName(_ inArchiveName: String, asClassName trueName: String)
```

## Parameters

- `inArchiveName`: The ostensible name of a class in an archive.
- `trueName`: The name of the class to use when instantiating objects whose ostensible class, according to the archived data, is `nameInArchive`.

## Discussion

This method enables easy conversion of unarchived data when the name of a class has changed since the archive was created.

Note that there’s also a class method of the same name. The class method has precedence in case of conflicts.

## See Also

### Substituting classes or objects

- [`classNameDecoded(forArchiveClassName:)`](classnamedecoded(forarchiveclassname_)-swift.type.method~5031d2.md) — Returns the name of the class used when instantiating objects whose ostensible class, according to the archived data, is a given name. *(deprecated)*
- [`decodeClassName(_:asClassName:)`](decodeclassname(__asclassname_)-swift.type.method~1bac77.md) — Instructs instances of `NSUnarchiver` to use the class with a given name when instantiating objects whose ostensible class, according to the archived data, is another given name. *(deprecated)*
- [`classNameDecoded(forArchiveClassName:)`](classnamedecoded(forarchiveclassname_)-swift.method~b2be46.md) — Returns the name of the class that will be used when instantiating objects whose ostensible class, according to the archived data, is a given name. *(deprecated)*
- [`replace(_:with:)`](replace(__with_)~b329c7.md) — Causes the receiver to substitute one given object for another whenever the latter is extracted from the archive. *(deprecated)*
