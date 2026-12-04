---
title: "classNameDecoded(forArchiveClassName:)"
path: /documentation/foundation/nsunarchiver/classnamedecoded(forarchiveclassname:)-swift.method
url: https://developer.apple.com/documentation/foundation/nsunarchiver/classnamedecoded(forarchiveclassname:)-swift.method
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# classNameDecoded(forArchiveClassName:)

*Instance Method*

Returns the name of the class that will be used when instantiating objects whose ostensible class, according to the archived data, is a given name.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```swift
func classNameDecoded(forArchiveClassName inArchiveName: String) -> String
```

## Parameters

- `inArchiveName`: The ostensible name of a class in an archive.

## Return Value

The name of the class that will be used when instantiating objects whose ostensible class, according to the archived data, is `nameInArchive`. Returns `nameInArchive` unless a substitute name has been specified using the instance method (not the class method) [`decodeClassName(_:asClassName:)`](decodeclassname(__asclassname_)-swift.method~1229b6.md).

## See Also

### Substituting classes or objects

- [`classNameDecoded(forArchiveClassName:)`](classnamedecoded(forarchiveclassname_)-swift.type.method~5031d2.md) — Returns the name of the class used when instantiating objects whose ostensible class, according to the archived data, is a given name. *(deprecated)*
- [`decodeClassName(_:asClassName:)`](decodeclassname(__asclassname_)-swift.type.method~1bac77.md) — Instructs instances of `NSUnarchiver` to use the class with a given name when instantiating objects whose ostensible class, according to the archived data, is another given name. *(deprecated)*
- [`decodeClassName(_:asClassName:)`](decodeclassname(__asclassname_)-swift.method~1229b6.md) — Instructs the receiver to use the class with a given name when instantiating objects whose ostensible class, according to the archived data, is another given name. *(deprecated)*
- [`replace(_:with:)`](replace(__with_)~b329c7.md) — Causes the receiver to substitute one given object for another whenever the latter is extracted from the archive. *(deprecated)*
