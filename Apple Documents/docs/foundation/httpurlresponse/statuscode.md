---
title: "statusCode"
path: /documentation/foundation/httpurlresponse/statuscode
url: https://developer.apple.com/documentation/foundation/httpurlresponse/statuscode
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# statusCode

*Instance Property*

The response’s HTTP status code.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var statusCode: Int { get }
```

## Discussion

See [RFC 2616](http://www.ietf.org/rfc/rfc2616.txt) for details.

## See Also

### Getting response status codes

- [`localizedString(forStatusCode:)`](localizedstring(forstatuscode_)~4bf9b1.md) — Returns a localized string corresponding to a specified HTTP status code.
