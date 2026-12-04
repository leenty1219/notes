---
title: "init(object:forKey:)"
path: /documentation/foundation/nsdictionary/init(object:forkey:)
url: https://developer.apple.com/documentation/foundation/nsdictionary/init(object:forkey:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(object:forKey:)

*Initializer*

Creates a dictionary containing a given key and value.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(object: Any, forKey key: any NSCopying)
```

## Parameters

- `object`: The value corresponding to `aKey`.

  If this value is `nil`, an [`invalidArgumentException`](../nsexceptionname/invalidargumentexception.md) is raised.
- `key`: The key for `anObject`.

  If this value is `nil`, an [`invalidArgumentException`](../nsexceptionname/invalidargumentexception.md) is raised.

## Return Value

A new dictionary containing a single object, `object`, for a single key, `aKey`.

## See Also

### Creating a Dictionary from Objects and Keys

- [`init(objects:forKeys:)`](init(objects_forkeys_)~32f631.md) — Initializes a newly allocated dictionary with key-value pairs constructed from the provided arrays of keys and objects.
- [`init(objects:forKeys:count:)`](init(objects_forkeys_count_)~829050.md) — Initializes a newly allocated dictionary with the specified number of key-value pairs constructed from the provided C arrays of keys and objects.
