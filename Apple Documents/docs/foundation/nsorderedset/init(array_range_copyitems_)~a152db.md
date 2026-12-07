---
title: "init(array:range:copyItems:)"
path: /documentation/foundation/nsorderedset/init(array:range:copyitems:)
url: https://developer.apple.com/documentation/foundation/nsorderedset/init(array:range:copyitems:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(array:range:copyItems:)

*Initializer*

Initializes a newly allocated set with the objects that are contained in the specified range of an array, optionally copying the items.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(array set: [Any], range: NSRange, copyItems flag: Bool)
```

## Parameters

- `set`: An array of objects to add to the new set.

  If the same object appears more than once in array, it is represented only once in the returned ordered set.
- `range`: The range of objects in `array` to add to the ordered set.
- `flag`: If [`true`](../../swift/true.md) the objects are copied to the ordered set; otherwise [`false`](../../swift/false.md).

## Return Value

An initialized ordered set containing a uniqued collection of the objects contained in specified range of the array.

## See Also

### Initializing an Ordered Set

- [`init(array:)`](init(array_)~c3ba9b.md) — Initializes a newly allocated set with the objects that are contained in a given array.
- [`init(array:copyItems:)`](init(array_copyitems_)~74a8f6.md) — Initializes a newly allocated set with the objects that are contained in a given array, optionally copying the items.
- [`init(object:)`](init(object_)~3d51e2.md) — Initializes a new ordered set with the object.
- [`init(objects:count:)`](init(objects_count_)-2ai32~6fe50a.md) — Initializes a newly allocated set with a specified number of objects from a given C array of objects.
- [`init(orderedSet:)`](init(orderedset_)~3dc903.md) — Initializes a new ordered set with the contents of a set.
- [`init(orderedSet:copyItems:)`](init(orderedset_copyitems_)~d4fe74.md) — Initializes a new ordered set with the contents of a set, optionally copying the items.
- [`init(orderedSet:range:copyItems:)`](init(orderedset_range_copyitems_)~6d937d.md) — Initializes a new ordered set with the contents of an ordered set, optionally copying the items.
- [`init(set:)`](init(set_)~4a6c6e.md) — Initializes a new ordered set with the contents of a set.
- [`init(set:copyItems:)`](init(set_copyitems_)~8176c9.md) — Initializes a new ordered set with the contents of a set, optionally copying the objects in the set.
- [`init()`](init().md) — Initializes a newly allocated ordered set.
