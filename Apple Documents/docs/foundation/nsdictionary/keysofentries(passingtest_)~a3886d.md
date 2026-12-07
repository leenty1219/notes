---
title: "keysOfEntries(passingTest:)"
path: /documentation/foundation/nsdictionary/keysofentries(passingtest:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/keysofentries(passingtest:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# keysOfEntries(passingTest:)

*Instance Method*

Returns the set of keys whose corresponding value satisfies a constraint described by a block object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func keysOfEntries(passingTest predicate: (Any, Any, UnsafeMutablePointer<ObjCBool>) -> Bool) -> Set<AnyHashable>
```

## Parameters

- `predicate`: A block object that specifies constraints for values in the dictionary.

## Return Value

The set of keys whose corresponding value satisfies `predicate`.

## See Also

### Related Documentation

- [`enumerateKeysAndObjects(_:)`](enumeratekeysandobjects(__)~ac925b.md) — Applies a given block object to the entries of the dictionary.

### Filtering Dictionaries

- [`keysOfEntries(options:passingTest:)`](keysofentries(options_passingtest_)~c3e33a.md) — Returns the set of keys whose corresponding value satisfies a constraint described by a block object.
