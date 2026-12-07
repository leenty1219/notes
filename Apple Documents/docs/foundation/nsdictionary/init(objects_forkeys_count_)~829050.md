---
title: "init(objects:forKeys:count:)"
path: /documentation/foundation/nsdictionary/init(objects:forkeys:count:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/init(objects:forkeys:count:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(objects:forKeys:count:)

*Initializer*

Initializes a newly allocated dictionary with the specified number of key-value pairs constructed from the provided C arrays of keys and objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(objects: UnsafePointer<AnyObject>?, forKeys keys: UnsafePointer<any NSCopying>?, count cnt: Int)
```

## Parameters

- `objects`: A C array of values for the new dictionary.
- `keys`: A C array of keys for the new dictionary. Each key is copied (using [`copy(with:)`](../nscopying/copy(with_)~ded7d4.md); keys must conform to the `NSCopying` protocol), and the copy is added to the new dictionary.
- `cnt`: The number of elements to use from the `keys` and `objects` arrays. `count` must not exceed the number of elements in `objects` or `keys`.

## Discussion

This method steps through the `objects` and `keys` arrays, creating entries in the new dictionary as it goes. An `NSInvalidArgumentException` is raised if a key or value object is `nil`.

This method is a designated initializer of `NSDictionary`.

## See Also

### Related Documentation

- [`init()`](init().md) — Initializes a newly allocated dictionary.

### Creating a Dictionary from Objects and Keys

- [`init(objects:forKeys:)`](init(objects_forkeys_)~32f631.md) — Initializes a newly allocated dictionary with key-value pairs constructed from the provided arrays of keys and objects.
- [`init(object:forKey:)`](init(object_forkey_)~935c27.md) — Creates a dictionary containing a given key and value.
