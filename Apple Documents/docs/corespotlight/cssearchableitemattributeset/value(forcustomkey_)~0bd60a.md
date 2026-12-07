---
title: "value(forCustomKey:)"
path: /documentation/corespotlight/cssearchableitemattributeset/value(forcustomkey:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/value(forcustomkey:)
kind: method
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# value(forCustomKey:)

*Instance Method*

Returns the value associated with the specified custom attribute key.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
func value(forCustomKey key: CSCustomAttributeKey) -> (any NSSecureCoding)?
```

## Parameters

- `key`: The custom attribute key.

## Return Value

The value associated with the custom attribute key.

## See Also

### Accessing custom attributes

- [`setValue(_:forCustomKey:)`](setvalue(__forcustomkey_)~843151.md) — Sets the value for a custom attribute key.
