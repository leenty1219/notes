---
title: "dictionaryWithValues(forKeys:)"
path: /documentation/objectivec/nsobject-swift.class/dictionarywithvalues(forkeys:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/dictionarywithvalues(forkeys:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# dictionaryWithValues(forKeys:)

*Instance Method*

Returns a dictionary containing the property values identified by each of the keys in a given array.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func dictionaryWithValues(forKeys keys: [String]) -> [String : Any]
```

## Parameters

- `keys`: An array containing `NSString` objects that identify properties of the receiver.

## Return Value

A dictionary containing as keys the property names in `keys`, with corresponding values being the corresponding property values.

## Discussion

The default implementation invokes [`value(forKey:)`](value(forkey_)~1e7783.md) for each key in `keys` and substitutes `NSNull` values in the dictionary for returned `nil` values.

## See Also

### Related Documentation

- [`setValuesForKeys(_:)`](setvaluesforkeys(__)~8a1a7f.md) — Sets properties of the receiver with values from a given dictionary, using its keys to identify the properties.

### Getting Values

- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns the value for the property identified by a given key.
- [`value(forKeyPath:)`](value(forkeypath_)~9103f5.md) — Returns the value for the derived property identified by a given key path.
- [`value(forUndefinedKey:)`](value(forundefinedkey_)~92f64a.md) — Invoked by [`value(forKey:)`](value(forkey_)~1e7783.md) when it finds no property corresponding to a given key.
- [`mutableArrayValue(forKey:)`](mutablearrayvalue(forkey_)~84d523.md) — Returns a mutable array proxy that provides read-write access to an ordered to-many relationship specified by a given key.
- [`mutableArrayValue(forKeyPath:)`](mutablearrayvalue(forkeypath_)~47ca31.md) — Returns a mutable array that provides read-write access to the ordered to-many relationship specified by a given key path.
- [`mutableSetValue(forKey:)`](mutablesetvalue(forkey_)~2a9de6.md) — Returns a mutable set proxy that provides read-write access to the unordered to-many relationship specified by a given key.
- [`mutableSetValue(forKeyPath:)`](mutablesetvalue(forkeypath_)~f426a0.md) — Returns a mutable set that provides read-write access to the unordered to-many relationship specified by a given key path.
- [`mutableOrderedSetValue(forKey:)`](mutableorderedsetvalue(forkey_)~a24ea8.md) — Returns a mutable ordered set that provides read-write access to the uniquing ordered to-many relationship specified by a given key.
- [`mutableOrderedSetValue(forKeyPath:)`](mutableorderedsetvalue(forkeypath_)~708bf3.md) — Returns a mutable ordered set that provides read-write access to the uniquing ordered to-many relationship specified by a given key path.
