---
title: "localizedString(forStatusCode:)"
path: /documentation/foundation/httpurlresponse/localizedstring(forstatuscode:)
url: https://developer.apple.com/documentation/foundation/httpurlresponse/localizedstring(forstatuscode:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localizedString(forStatusCode:)

*Type Method*

Returns a localized string corresponding to a specified HTTP status code.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func localizedString(forStatusCode statusCode: Int) -> String
```

## Parameters

- `statusCode`: The HTTP status code. See [RFC 2616](http://www.ietf.org/rfc/rfc2616.txt) for details.

## Return Value

A localized string suitable for displaying to users that describes the specified status code.

## See Also

### Getting response status codes

- [`statusCode`](statuscode.md) — The response’s HTTP status code.
