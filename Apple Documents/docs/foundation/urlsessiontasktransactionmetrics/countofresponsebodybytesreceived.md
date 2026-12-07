---
title: "countOfResponseBodyBytesReceived"
path: /documentation/foundation/urlsessiontasktransactionmetrics/countofresponsebodybytesreceived
url: https://developer.apple.com/documentation/foundation/urlsessiontasktransactionmetrics/countofresponsebodybytesreceived
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# countOfResponseBodyBytesReceived

*Instance Property*

The number of bytes transferred for the response body.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var countOfResponseBodyBytesReceived: Int64 { get }
```

## Discussion

This value includes protocol-specific framing, transfer encoding, and content encoding.

## See Also

### Accessing data transfer metrics

- [`countOfRequestBodyBytesBeforeEncoding`](countofrequestbodybytesbeforeencoding.md) — The size of the upload body data, file, or stream, in bytes.
- [`countOfRequestBodyBytesSent`](countofrequestbodybytessent.md) — The number of bytes transferred for the request body.
- [`countOfRequestHeaderBytesSent`](countofrequestheaderbytessent.md) — The number of bytes transferred for the request header.
- [`countOfResponseBodyBytesAfterDecoding`](countofresponsebodybytesafterdecoding.md) — The size of data delivered to your delegate or completion handler.
- [`countOfResponseHeaderBytesReceived`](countofresponseheaderbytesreceived.md) — The number of bytes transferred for the response header.
