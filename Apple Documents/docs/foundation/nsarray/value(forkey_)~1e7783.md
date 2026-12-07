---
title: "value(forKey:)"
path: /documentation/foundation/nsarray/value(forkey:)
url: https://developer.apple.com/documentation/foundation/nsarray/value(forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# value(forKey:)

*Instance Method*

Returns an array containing the results of invoking [`value(forKey:)`](value(forkey_)~1e7783.md) using `key` on each of the array’s objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func value(forKey key: String) -> Any
```

## Parameters

- `key`: The key to retrieve.

## Return Value

The value of the retrieved key.

## Discussion

The returned array contains `NSNull` elements for each object that returns `nil`.

## See Also

### Key-Value Coding

- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Invokes [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) on each of the array’s items using the specified `value` and `key`.
