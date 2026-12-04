---
title: "init(set:)"
path: /documentation/foundation/nsset/init(set:)-1xovx
url: https://developer.apple.com/documentation/foundation/nsset/init(set:)-1xovx
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(set:)

*Initializer*

Initializes a newly allocated set and adds to it objects from another given set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(set: Set<AnyHashable>)
```

## Parameters

- `set`: A set containing objects to add to the receiving set. Each object is retained as it is added.

## Return Value

An initialized objects set containing the objects from `set`. The returned set might be different than the original receiver.

## See Also

### Initializing a Set

- [`init(array:)`](init(array_)~c3ba9b.md) — Initializes a newly allocated set with the objects that are contained in a given array.
- [`init(objects:count:)`](init(objects_count_)-7kift~e09a29.md) — Initializes a newly allocated set with a specified number of objects from a given C array of objects.
- [`init(set:copyItems:)`](init(set_copyitems_)~8176c9.md) — Initializes a newly allocated set and adds to it members of another given set.
- [`init()`](init().md) — Initializes a newly allocated set.
