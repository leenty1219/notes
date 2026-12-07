---
title: "mainDocumentURL"
path: /documentation/foundation/urlrequest/maindocumenturl
url: https://developer.apple.com/documentation/foundation/urlrequest/maindocumenturl
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# mainDocumentURL

*Instance Property*

The main document URL associated with this request.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var mainDocumentURL: URL? { get set }
```

## Discussion

This URL is used for the cookie “same domain as main document” policy.

## See Also

### Accessing request components

- [`httpMethod`](httpmethod.md) — The HTTP request method.
- [`url`](url.md) — The URL of the request.
- [`httpBody`](httpbody.md) — The data sent as the message body of a request, such as for an HTTP POST request.
- [`httpBodyStream`](httpbodystream.md) — The stream used to deliver the HTTP body.
