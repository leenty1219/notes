---
title: "httpBody"
path: /documentation/foundation/urlrequest/httpbody
url: https://developer.apple.com/documentation/foundation/urlrequest/httpbody
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# httpBody

*Instance Property*

The data sent as the message body of a request, such as for an HTTP POST request.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var httpBody: Data? { get set }
```

## See Also

### Accessing request components

- [`httpMethod`](httpmethod.md) — The HTTP request method.
- [`url`](url.md) — The URL of the request.
- [`httpBodyStream`](httpbodystream.md) — The stream used to deliver the HTTP body.
- [`mainDocumentURL`](maindocumenturl.md) — The main document URL associated with this request.
