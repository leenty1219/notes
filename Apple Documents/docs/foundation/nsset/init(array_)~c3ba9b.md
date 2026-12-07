---
title: "init(array:)"
path: /documentation/foundation/nsset/init(array:)
url: https://developer.apple.com/documentation/foundation/nsset/init(array:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(array:)

*Initializer*

Initializes a newly allocated set with the objects that are contained in a given array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(array: [Any])
```

## Parameters

- `array`: An array of objects to add to the new set. If the same object appears more than once in `array`, it is represented only once in the returned set. Each object receives a [`retain`](../../objectivec/nsobject-c.protocol/retain.md) message as it is added to the set.

## Return Value

An initialized set with the contents of `array`. The returned set might be different than the original receiver.

## See Also

### Initializing a Set

- [`init(objects:count:)`](init(objects_count_)-7kift~e09a29.md) — Initializes a newly allocated set with a specified number of objects from a given C array of objects.
- [`init(set:)`](init(set_)-1xovx~1ef478.md) — Initializes a newly allocated set and adds to it objects from another given set.
- [`init(set:copyItems:)`](init(set_copyitems_)~8176c9.md) — Initializes a newly allocated set and adds to it members of another given set.
- [`init()`](init().md) — Initializes a newly allocated set.
