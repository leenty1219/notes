---
title: "setValue(_:forKey:)"
path: /documentation/foundation/nsset/setvalue(_:forkey:)
url: https://developer.apple.com/documentation/foundation/nsset/setvalue(_:forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setValue(_:forKey:)

*Instance Method*

Invokes `setValue:forKey:` on each of the set’s members.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setValue(_ value: Any?, forKey key: String)
```

## Parameters

- `value`: The value for the property identified by `key`.
- `key`: The name of one of the properties of the set’s members.

## See Also

### Comparing Sets

- [`isSubset(of:)`](issubset(of_)~fd5a80.md) — Returns a Boolean value that indicates whether every object in the receiving set is also present in another given set.
- [`intersects(_:)`](intersects(__)~05159f.md) — Returns a Boolean value that indicates whether at least one object in the receiving set is also present in another given set.
- [`isEqual(to:)`](isequal(to_)~36f94a.md) — Compares the receiving set to another set.
- [`value(forKey:)`](value(forkey_)~1e7783.md) — Return a set containing the results of invoking `valueForKey:` on each of the receiving set’s members.
