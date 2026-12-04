---
title: "subscript(_:)"
path: /documentation/foundation/nsdictionary/subscript(_:)-52n56
url: https://developer.apple.com/documentation/foundation/nsdictionary/subscript(_:)-52n56
kind: subscript
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# subscript(_:)

*Instance Subscript*

Returns the value associated with a given key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
subscript(key: any NSCopying) -> Any? { get }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
subscript(key: any NSCopying) -> Any? { get set }
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `key`: The key for which to return the corresponding value.

## Return Value

The value associated with `key`, or `nil` if no value is associated with `aKey`.

## Discussion

This method has the same behavior as the [`object(forKey:)`](object(forkey_)~d522e8.md) method.

You shouldn’t need to call this method directly. Instead, this method is called when accessing an object by key using subscripting.

```objc
id value = dictionary[@"key"]; // equivalent to [dictionary objectForKeyedSubscript:@"key"]
```

## See Also

### Accessing Keys and Values

- [`allKeys`](allkeys.md) — A new array containing the dictionary’s keys, or an empty array if the dictionary has no entries.
- [`allKeys(for:)`](allkeys(for_)~c32175.md) — Returns a new array containing the keys corresponding to all occurrences of a given object in the dictionary.
- [`allValues`](allvalues.md) — A new array containing the dictionary’s values, or an empty array if the dictionary has no entries.
- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns the value associated with a given key.
- [`objects(forKeys:notFoundMarker:)`](objects(forkeys_notfoundmarker_)~b91f72.md) — Returns as a static array the set of objects from the dictionary that corresponds to the specified keys.
- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the value associated with a given key.
- [`subscript(_:)`](subscript(__)-1bt1b~466e7a.md) — Accesses the value associated with a given key.
