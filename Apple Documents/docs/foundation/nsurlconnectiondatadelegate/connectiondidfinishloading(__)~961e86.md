---
title: "connectionDidFinishLoading(_:)"
path: /documentation/foundation/nsurlconnectiondatadelegate/connectiondidfinishloading(_:)
url: https://developer.apple.com/documentation/foundation/nsurlconnectiondatadelegate/connectiondidfinishloading(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# connectionDidFinishLoading(_:)

*Instance Method*

Sent when a connection has finished loading successfully.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func connectionDidFinishLoading(_ connection: NSURLConnection)
```

## Parameters

- `connection`: The connection sending the message.

## Discussion

The delegate will receive no further messages for `connection`.

## See Also

### Receiving Connection Progress

- [`connection(_:didSendBodyData:totalBytesWritten:totalBytesExpectedToWrite:)`](connection(__didsendbodydata_totalbyteswritten_totalbytesexpectedtowrite_)~912260.md) — Sent as the body (message data) of a request is transmitted (such as in an HTTP POST request).
