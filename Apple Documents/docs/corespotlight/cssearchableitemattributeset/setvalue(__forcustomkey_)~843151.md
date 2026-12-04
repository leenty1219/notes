---
title: "setValue(_:forCustomKey:)"
path: /documentation/corespotlight/cssearchableitemattributeset/setvalue(_:forcustomkey:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/setvalue(_:forcustomkey:)
kind: method
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# setValue(_:forCustomKey:)

*Instance Method*

Sets the value for a custom attribute key.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
func setValue(_ value: (any NSSecureCoding)?, forCustomKey key: CSCustomAttributeKey)
```

## Parameters

- `value`: The value of the custom attribute. Values must be common property list types, such as [`NSString`](../../foundation/nsstring.md), [`NSNumber`](../../foundation/nsnumber.md), [`NSNull`](../../foundation/nsnull.md), [`NSData`](../../foundation/nsdata.md), or [`NSDate`](../../foundation/nsdate.md), or an array of property list types.
- `key`: The custom attribute key.

## See Also

### Accessing custom attributes

- [`value(forCustomKey:)`](value(forcustomkey_)~0bd60a.md) — Returns the value associated with the specified custom attribute key.
