---
title: "remove(_:)"
path: /documentation/foundation/nscountedset/remove(_:)
url: https://developer.apple.com/documentation/foundation/nscountedset/remove(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# remove(_:)

*Instance Method*

Removes a given object from the set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func remove(_ object: Any)
```

## Parameters

- `object`: The object to remove from the set.

## Discussion

If `object` is present in the set, decrements the count associated with it. If the count is decremented to `0`, `object` is removed from the set. [`remove(_:)`](remove(__)~429b14.md) does nothing if `object` is not present in the set.

## See Also

### Related Documentation

- [`count(for:)`](count(for_)~c0e873.md) — Returns the count associated with a given object in the set.

### Adding and Removing Entries

- [`add(_:)`](add(__)~29d7c7.md) — Adds a given object to the set.
