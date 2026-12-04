---
title: "countOfResponseBodyBytesAfterDecoding"
path: /documentation/foundation/urlsessiontasktransactionmetrics/countofresponsebodybytesafterdecoding
url: https://developer.apple.com/documentation/foundation/urlsessiontasktransactionmetrics/countofresponsebodybytesafterdecoding
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# countOfResponseBodyBytesAfterDecoding

*Instance Property*

The size of data delivered to your delegate or completion handler.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var countOfResponseBodyBytesAfterDecoding: Int64 { get }
```

## See Also

### Accessing data transfer metrics

- [`countOfRequestBodyBytesBeforeEncoding`](countofrequestbodybytesbeforeencoding.md) — The size of the upload body data, file, or stream, in bytes.
- [`countOfRequestBodyBytesSent`](countofrequestbodybytessent.md) — The number of bytes transferred for the request body.
- [`countOfRequestHeaderBytesSent`](countofrequestheaderbytessent.md) — The number of bytes transferred for the request header.
- [`countOfResponseBodyBytesReceived`](countofresponsebodybytesreceived.md) — The number of bytes transferred for the response body.
- [`countOfResponseHeaderBytesReceived`](countofresponseheaderbytesreceived.md) — The number of bytes transferred for the response header.
