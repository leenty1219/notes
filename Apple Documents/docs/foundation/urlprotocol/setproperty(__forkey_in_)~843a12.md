---
title: "setProperty(_:forKey:in:)"
path: /documentation/foundation/urlprotocol/setproperty(_:forkey:in:)
url: https://developer.apple.com/documentation/foundation/urlprotocol/setproperty(_:forkey:in:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setProperty(_:forKey:in:)

*Type Method*

Sets the property associated with the specified key in the specified request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func setProperty(_ value: Any, forKey key: String, in request: NSMutableURLRequest)
```

## Parameters

- `value`: The value to set for the specified property.
- `key`: The key for the specified property.
- `request`: The request for which to create the property.

## Discussion

Use this method to provide an interface for protocol implementors to customize protocol-specific information associated with [`URLRequest`](../urlrequest.md) objects.

## See Also

### Getting and setting request properties

- [`property(forKey:in:)`](property(forkey_in_)~2c2691.md) — Fetches the property associated with the specified key in the specified request.
- [`removeProperty(forKey:in:)`](removeproperty(forkey_in_)~9badd1.md) — Removes the property associated with the specified key in the specified request.
