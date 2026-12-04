---
title: "removeProperty(forKey:in:)"
path: /documentation/foundation/urlprotocol/removeproperty(forkey:in:)
url: https://developer.apple.com/documentation/foundation/urlprotocol/removeproperty(forkey:in:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeProperty(forKey:in:)

*Type Method*

Removes the property associated with the specified key in the specified request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func removeProperty(forKey key: String, in request: NSMutableURLRequest)
```

## Parameters

- `key`: The key whose value should be removed.
- `request`: The request from which to remove the property value.

## Discussion

This method is used to provide an interface for protocol implementors to customize protocol-specific information associated with [`URLRequest`](../urlrequest.md) objects, or [`NSMutableURLRequest`](../nsmutableurlrequest.md) objects in Objective-C.

## See Also

### Getting and setting request properties

- [`property(forKey:in:)`](property(forkey_in_)~2c2691.md) — Fetches the property associated with the specified key in the specified request.
- [`setProperty(_:forKey:in:)`](setproperty(__forkey_in_)~843a12.md) — Sets the property associated with the specified key in the specified request.
