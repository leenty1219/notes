---
title: "contains(_:)"
path: /documentation/foundation/nshashtable/contains(_:)
url: https://developer.apple.com/documentation/foundation/nshashtable/contains(_:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# contains(_:)

*Instance Method*

Returns a Boolean value that indicates whether the hash table contains a given object.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func contains(_ anObject: ObjectType?) -> Bool
```

## Parameters

- `anObject`: The object to test for membership in the hash table.

## Return Value

[`true`](../../swift/true.md) if the hash table contains `anObject`, otherwise [`false`](../../swift/false.md).

## Discussion

The equality test used depends on the personality option selected. For instance, choosing the [`objectPersonality`](../nspointerfunctions/options/objectpersonality.md) option will use `isEqual:` to determine equality. See [`NSPointerFunctions.Options`](../nspointerfunctions/options.md) for more information on personality options and their corresponding equality tests.

## See Also

### Accessing Content

- [`anyObject`](anyobject.md) — One of the objects in the hash table.
- [`allObjects`](allobjects.md) — The hash table’s members.
- [`setRepresentation`](setrepresentation.md) — A set that contains the hash table’s members.
- [`count`](count.md) — The number of elements in the hash table.
- [`member(_:)`](member(__)~8c1c2e.md) — Determines whether the hash table contains a given object, and returns that object if it is present
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each object in the hash table.
