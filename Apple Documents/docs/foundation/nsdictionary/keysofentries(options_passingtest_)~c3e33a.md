---
title: "keysOfEntries(options:passingTest:)"
path: /documentation/foundation/nsdictionary/keysofentries(options:passingtest:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/keysofentries(options:passingtest:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# keysOfEntries(options:passingTest:)

*Instance Method*

Returns the set of keys whose corresponding value satisfies a constraint described by a block object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func keysOfEntries(options opts: NSEnumerationOptions = [], passingTest predicate: (Any, Any, UnsafeMutablePointer<ObjCBool>) -> Bool) -> Set<AnyHashable>
```

## Parameters

- `opts`: A bit mask of enumeration options.
- `predicate`: A block object that specifies constraints for values in the dictionary.

## Return Value

The set of keys whose corresponding value satisfies `predicate`.

## See Also

### Related Documentation

- [`enumerateKeysAndObjects(options:using:)`](enumeratekeysandobjects(options_using_)~e122ee.md) — Applies a given block object to the entries of the dictionary, with options specifying how the enumeration is performed.

### Filtering Dictionaries

- [`keysOfEntries(passingTest:)`](keysofentries(passingtest_)~a3886d.md) — Returns the set of keys whose corresponding value satisfies a constraint described by a block object.
