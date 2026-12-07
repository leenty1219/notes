---
title: "value(forKey:)"
path: /documentation/foundation/nsset/value(forkey:)
url: https://developer.apple.com/documentation/foundation/nsset/value(forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# value(forKey:)

*Instance Method*

Return a set containing the results of invoking `valueForKey:` on each of the receiving set’s members.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func value(forKey key: String) -> Any
```

## Parameters

- `key`: The name of one of the properties of the receiving set’s members.

## Return Value

A set containing the results of invoking `valueForKey:` (with the argument `key`) on each of the receiving set’s members.

## Discussion

The returned set might not have the same number of members as the receiving set. The returned set will not contain any elements corresponding to instances of `valueForKey:` returning `nil` (note that this is in contrast with `NSArray`’s implementation, which may put `NSNull` values in the arrays it returns).

## See Also

### Comparing Sets

- [`isSubset(of:)`](issubset(of_)~fd5a80.md) — Returns a Boolean value that indicates whether every object in the receiving set is also present in another given set.
- [`intersects(_:)`](intersects(__)~05159f.md) — Returns a Boolean value that indicates whether at least one object in the receiving set is also present in another given set.
- [`isEqual(to:)`](isequal(to_)~36f94a.md) — Compares the receiving set to another set.
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Invokes `setValue:forKey:` on each of the set’s members.
