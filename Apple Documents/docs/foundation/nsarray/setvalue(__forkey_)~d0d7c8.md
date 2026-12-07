---
title: "setValue(_:forKey:)"
path: /documentation/foundation/nsarray/setvalue(_:forkey:)
url: https://developer.apple.com/documentation/foundation/nsarray/setvalue(_:forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setValue(_:forKey:)

*Instance Method*

Invokes [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) on each of the array’s items using the specified `value` and `key`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setValue(_ value: Any?, forKey key: String)
```

## Parameters

- `value`: The object value.
- `key`: The key to store the value.

## See Also

### Key-Value Coding

- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns an array containing the results of invoking [`value(forKey:)`](value(forkey_)~1e7783.md) using `key` on each of the array’s objects.
