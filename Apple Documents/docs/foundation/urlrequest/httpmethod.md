---
title: "httpMethod"
path: /documentation/foundation/urlrequest/httpmethod
url: https://developer.apple.com/documentation/foundation/urlrequest/httpmethod
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# httpMethod

*Instance Property*

The HTTP request method.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var httpMethod: String? { get set }
```

## Mentioned in

- [Uploading data to a website](../uploading-data-to-a-website.md)

## Discussion

The default HTTP method is “GET”.

## See Also

### Accessing request components

- [`url`](url.md) — The URL of the request.
- [`httpBody`](httpbody.md) — The data sent as the message body of a request, such as for an HTTP POST request.
- [`httpBodyStream`](httpbodystream.md) — The stream used to deliver the HTTP body.
- [`mainDocumentURL`](maindocumenturl.md) — The main document URL associated with this request.
