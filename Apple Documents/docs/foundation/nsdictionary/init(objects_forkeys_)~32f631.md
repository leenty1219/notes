---
title: "init(objects:forKeys:)"
path: /documentation/foundation/nsdictionary/init(objects:forkeys:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/init(objects:forkeys:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(objects:forKeys:)

*Initializer*

Initializes a newly allocated dictionary with key-value pairs constructed from the provided arrays of keys and objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(objects: [Any], forKeys keys: [any NSCopying])
```

## Parameters

- `objects`: An array containing the values for the new dictionary.
- `keys`: An array containing the keys for the new dictionary. Each key is copied (using [`copy(with:)`](../nscopying/copy(with_)~ded7d4.md); keys must conform to the `NSCopying` protocol), and the copy is added to the new dictionary.

## Discussion

This method steps through the `objects` and `keys` arrays, creating entries in the new dictionary as it goes. An `NSInvalidArgumentException` is raised if the objects and keys arrays do not have the same number of elements.

## See Also

### Creating a Dictionary from Objects and Keys

- [`init(objects:forKeys:count:)`](init(objects_forkeys_count_)~829050.md) — Initializes a newly allocated dictionary with the specified number of key-value pairs constructed from the provided C arrays of keys and objects.
- [`init(object:forKey:)`](init(object_forkey_)~935c27.md) — Creates a dictionary containing a given key and value.
