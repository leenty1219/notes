---
title: "value(forKey:)"
path: /documentation/objectivec/nsobject-swift.class/value(forkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/value(forkey:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# value(forKey:)

*Instance Method*

Returns the value for the property identified by a given key.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func value(forKey key: String) -> Any?
```

## Parameters

- `key`: The name of one of the receiver’s properties.

## Return Value

The value for the property identified by `key`.

## Discussion

The search pattern that `valueForKey:` uses to find the correct value to return is described in [Accessor Search Patterns](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/SearchImplementation.html#//apple_ref/doc/uid/20000955) in [Key-Value Coding Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/index.html#//apple_ref/doc/uid/10000107i).

## See Also

### Related Documentation

- [Key-Value Coding Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/index.html#//apple_ref/doc/uid/10000107i)

### Getting Values

- [`value(forKeyPath:)`](value(forkeypath_)~9103f5.md) — Returns the value for the derived property identified by a given key path.
- [`dictionaryWithValues(forKeys:)`](dictionarywithvalues(forkeys_)~21d860.md) — Returns a dictionary containing the property values identified by each of the keys in a given array.
- [`value(forUndefinedKey:)`](value(forundefinedkey_)~92f64a.md) — Invoked by [`value(forKey:)`](value(forkey_)~1e7783.md) when it finds no property corresponding to a given key.
- [`mutableArrayValue(forKey:)`](mutablearrayvalue(forkey_)~84d523.md) — Returns a mutable array proxy that provides read-write access to an ordered to-many relationship specified by a given key.
- [`mutableArrayValue(forKeyPath:)`](mutablearrayvalue(forkeypath_)~47ca31.md) — Returns a mutable array that provides read-write access to the ordered to-many relationship specified by a given key path.
- [`mutableSetValue(forKey:)`](mutablesetvalue(forkey_)~2a9de6.md) — Returns a mutable set proxy that provides read-write access to the unordered to-many relationship specified by a given key.
- [`mutableSetValue(forKeyPath:)`](mutablesetvalue(forkeypath_)~f426a0.md) — Returns a mutable set that provides read-write access to the unordered to-many relationship specified by a given key path.
- [`mutableOrderedSetValue(forKey:)`](mutableorderedsetvalue(forkey_)~a24ea8.md) — Returns a mutable ordered set that provides read-write access to the uniquing ordered to-many relationship specified by a given key.
- [`mutableOrderedSetValue(forKeyPath:)`](mutableorderedsetvalue(forkeypath_)~708bf3.md) — Returns a mutable ordered set that provides read-write access to the uniquing ordered to-many relationship specified by a given key path.
