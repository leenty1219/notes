---
title: "property(forKey:in:)"
path: /documentation/foundation/urlprotocol/property(forkey:in:)
url: https://developer.apple.com/documentation/foundation/urlprotocol/property(forkey:in:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# property(forKey:in:)

*Type Method*

Fetches the property associated with the specified key in the specified request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func property(forKey key: String, in request: URLRequest) -> Any?
```

## Parameters

- `key`: The key of the desired property.
- `request`: The request whose properties are to be queried.

## Return Value

The property associated with `key`, or `nil` if no property has been stored for `key`.

## Discussion

Use this method to access protocol-specific information associated with [`URLRequest`](../urlrequest.md) objects.

## See Also

### Getting and setting request properties

- [`setProperty(_:forKey:in:)`](setproperty(__forkey_in_)~843a12.md) — Sets the property associated with the specified key in the specified request.
- [`removeProperty(forKey:in:)`](removeproperty(forkey_in_)~9badd1.md) — Removes the property associated with the specified key in the specified request.
