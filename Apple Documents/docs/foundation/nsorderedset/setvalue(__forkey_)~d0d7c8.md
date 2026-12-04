---
title: "setValue(_:forKey:)"
path: /documentation/foundation/nsorderedset/setvalue(_:forkey:)
url: https://developer.apple.com/documentation/foundation/nsorderedset/setvalue(_:forkey:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setValue(_:forKey:)

*Instance Method*

Invokes `setValue:forKey:` on each of the receiver’s members using the specified value and key

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setValue(_ value: Any?, forKey key: String)
```

## Parameters

- `value`: The object value.
- `key`: The key to store the value.

## See Also

### Key-Value Coding Support

- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns an ordered set containing the results of invoking `valueForKey:` using key on each of the ordered set’s objects.
