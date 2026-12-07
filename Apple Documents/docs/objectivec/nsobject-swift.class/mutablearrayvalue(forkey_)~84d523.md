---
title: "mutableArrayValue(forKey:)"
path: /documentation/objectivec/nsobject-swift.class/mutablearrayvalue(forkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/mutablearrayvalue(forkey:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# mutableArrayValue(forKey:)

*Instance Method*

Returns a mutable array proxy that provides read-write access to an ordered to-many relationship specified by a given key.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func mutableArrayValue(forKey key: String) -> NSMutableArray
```

## Parameters

- `key`: The name of an ordered to-many relationship.

## Return Value

A mutable array proxy that provides read-write access to the ordered to-many relationship specified by `key`.

## Discussion

Objects added to the mutable array become related to the receiver, and objects removed from the mutable array become unrelated. The default implementation recognizes the same simple accessor methods and array accessor methods as [`value(forKey:)`](value(forkey_)~1e7783.md), and follows the same direct instance variable access policies, but always returns a mutable collection proxy object instead of the immutable collection that [`value(forKey:)`](value(forkey_)~1e7783.md) would return.

The search pattern that `mutableArrayValueForKey:` uses is described in [Accessor Search Patterns](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/SearchImplementation.html#//apple_ref/doc/uid/20000955) in [Key-Value Coding Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/index.html#//apple_ref/doc/uid/10000107i).

## See Also

### Getting Values

- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns the value for the property identified by a given key.
- [`value(forKeyPath:)`](value(forkeypath_)~9103f5.md) — Returns the value for the derived property identified by a given key path.
- [`dictionaryWithValues(forKeys:)`](dictionarywithvalues(forkeys_)~21d860.md) — Returns a dictionary containing the property values identified by each of the keys in a given array.
- [`value(forUndefinedKey:)`](value(forundefinedkey_)~92f64a.md) — Invoked by [`value(forKey:)`](value(forkey_)~1e7783.md) when it finds no property corresponding to a given key.
- [`mutableArrayValue(forKeyPath:)`](mutablearrayvalue(forkeypath_)~47ca31.md) — Returns a mutable array that provides read-write access to the ordered to-many relationship specified by a given key path.
- [`mutableSetValue(forKey:)`](mutablesetvalue(forkey_)~2a9de6.md) — Returns a mutable set proxy that provides read-write access to the unordered to-many relationship specified by a given key.
- [`mutableSetValue(forKeyPath:)`](mutablesetvalue(forkeypath_)~f426a0.md) — Returns a mutable set that provides read-write access to the unordered to-many relationship specified by a given key path.
- [`mutableOrderedSetValue(forKey:)`](mutableorderedsetvalue(forkey_)~a24ea8.md) — Returns a mutable ordered set that provides read-write access to the uniquing ordered to-many relationship specified by a given key.
- [`mutableOrderedSetValue(forKeyPath:)`](mutableorderedsetvalue(forkeypath_)~708bf3.md) — Returns a mutable ordered set that provides read-write access to the uniquing ordered to-many relationship specified by a given key path.
