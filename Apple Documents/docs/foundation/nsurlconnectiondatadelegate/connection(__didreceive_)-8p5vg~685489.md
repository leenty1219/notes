---
title: "connection(_:didReceive:)"
path: /documentation/foundation/nsurlconnectiondatadelegate/connection(_:didreceive:)-8p5vg
url: https://developer.apple.com/documentation/foundation/nsurlconnectiondatadelegate/connection(_:didreceive:)-8p5vg
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# connection(_:didReceive:)

*Instance Method*

Sent as a connection loads data incrementally.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func connection(_ connection: NSURLConnection, didReceive data: Data)
```

## Parameters

- `connection`: The connection sending the message.
- `data`: The newly available data. The delegate should concatenate the contents of each `data` object delivered to build up the complete data for a URL load.

## Discussion

This method provides the only way for an asynchronous delegate to retrieve the loaded data. It is the responsibility of the delegate to retain or copy this data as it is delivered.

## See Also

### Handling Incoming Data

- [`connection(_:didReceive:)`](connection(__didreceive_)-8t66w~2bf8b7.md) — Sent when the connection has received sufficient data to construct the URL response for its request.
