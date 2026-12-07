---
title: "object(forKey:)"
path: /documentation/foundation/nsmaptable/object(forkey:)
url: https://developer.apple.com/documentation/foundation/nsmaptable/object(forkey:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# object(forKey:)

*Instance Method*

Returns a the value associated with a given key.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func object(forKey aKey: KeyType?) -> ObjectType?
```

## Parameters

- `aKey`: The key for which to return the corresponding value.

## Return Value

The value associated with `aKey`, or `nil` if no value is associated with `aKey`.

## See Also

### Accessing Content

- [`keyEnumerator()`](keyenumerator().md) — Returns an enumerator object that lets you access each key in the map table.
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each value in the map table.
- [`count`](count.md) — The number of key-value pairs in the map table.
