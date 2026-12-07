---
title: "object(forKey:)"
path: /documentation/foundation/nslocale/object(forkey:)
url: https://developer.apple.com/documentation/foundation/nslocale/object(forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# object(forKey:)

*Instance Method*

Returns the value of the component corresponding to the specified key.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func object(forKey key: NSLocale.Key) -> Any?
```

## Parameters

- `key`: The component for which to return the corresponding value. For possible values, see [`NSLocale.Key`](key.md).

## Return Value

The object corresponding to `key`.

## See Also

### Accessing Locale Information by Key

- [`displayName(forKey:value:)`](displayname(forkey_value_)~d8c370.md) — Returns the display name for the given locale component value.
- [`NSLocale.Key`](key.md) — The keys used to access components of a locale.
