---
title: "connectEndDate"
path: /documentation/foundation/urlsessiontasktransactionmetrics/connectenddate
url: https://developer.apple.com/documentation/foundation/urlsessiontasktransactionmetrics/connectenddate
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# connectEndDate

*Instance Property*

The time immediately after the task finished establishing the connection to the server.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var connectEndDate: Date? { get }
```

## Discussion

This value accounts for completion of security-related and other handshakes. The value will be `nil` if a persistent connection is used, or if the resource is retrieved from local resources.

## See Also

### Accessing temporal metrics

- [`fetchStartDate`](fetchstartdate.md) — The time when the task started fetching the resource, from the server or locally.
- [`domainLookupStartDate`](domainlookupstartdate.md) — The time immediately before the task started the name lookup for the resource.
- [`domainLookupEndDate`](domainlookupenddate.md) — The time after the name lookup was completed.
- [`connectStartDate`](connectstartdate.md) — The time immediately before the task started establishing a TCP connection to the server.
- [`secureConnectionStartDate`](secureconnectionstartdate.md) — The time immediately before the task started the TLS security handshake to secure the current connection.
- [`secureConnectionEndDate`](secureconnectionenddate.md) — The time immediately after the security handshake completed.
- [`requestStartDate`](requeststartdate.md) — The time immediately before the task started requesting the resource, regardless of whether it is retrieved from the server or local resources.
- [`requestEndDate`](requestenddate.md) — The time immediately after the task finished requesting the resource, regardless of whether it was retrieved from the server or local resources.
- [`responseStartDate`](responsestartdate.md) — The time immediately after the task received the first byte of the response from the server or from local resources.
- [`responseEndDate`](responseenddate.md) — The time immediately after the task received the last byte of the resource.
