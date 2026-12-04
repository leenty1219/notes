---
title: "URLRequest"
path: /documentation/foundation/urlrequest
url: https://developer.apple.com/documentation/foundation/urlrequest
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLRequest

*Structure*

A URL load request that is independent of protocol or URL scheme.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct URLRequest
```

## Mentioned in

- [Uploading data to a website](uploading-data-to-a-website.md)
- [Accessing cached data](accessing-cached-data.md)
- [Downloading files from websites](downloading-files-from-websites.md)
- [Downloading files in the background](downloading-files-in-the-background.md)
- [Processing URL session data task results with Combine](processing-url-session-data-task-results-with-combine.md)
- [Uploading streams of data](uploading-streams-of-data.md)

## Overview

[`URLRequest`](urlrequest.md) encapsulates two essential properties of a load request: the URL to load and the policies used to load it. In addition, for HTTP and HTTPS requests, [`URLRequest`](urlrequest.md) includes the HTTP method (`GET`, `POST`, and so on) and the HTTP headers.

[`URLRequest`](urlrequest.md) only represents information about the request. Use other classes, such as [`URLSession`](urlsession.md), to send the request to a server. See [Fetching website data into memory](fetching-website-data-into-memory.md) and [Uploading data to a website](uploading-data-to-a-website.md) for an introduction to these techniques.

When writing Swift code, favor this structure over the [`NSURLRequest`](nsurlrequest.md) and [`NSMutableURLRequest`](nsmutableurlrequest.md) classes.

Certain header fields are reserved; see [Reserved HTTP headers](nsurlrequest.md#Reserved-HTTP-headers).

## Topics

### Creating a request

- [`init(url:cachePolicy:timeoutInterval:)`](urlrequest/init(url_cachepolicy_timeoutinterval_)~a9b42a.md) — Creates and initializes a URL request with the given URL, cache policy, and timeout interval.

### Working with a cache policy

- [`cachePolicy`](urlrequest/cachepolicy-swift.property.md) — The request’s cache policy.
- [`URLRequest.CachePolicy`](urlrequest/cachepolicy-swift.typealias.md) — An alias for the cache policy.
- [`NSURLRequest.CachePolicy`](nsurlrequest/cachepolicy-swift.enum.md) — The constants used to specify interaction with the cached responses.

### Accessing request components

- [`httpMethod`](urlrequest/httpmethod.md) — The HTTP request method.
- [`url`](urlrequest/url.md) — The URL of the request.
- [`httpBody`](urlrequest/httpbody.md) — The data sent as the message body of a request, such as for an HTTP POST request.
- [`httpBodyStream`](urlrequest/httpbodystream.md) — The stream used to deliver the HTTP body.
- [`mainDocumentURL`](urlrequest/maindocumenturl.md) — The main document URL associated with this request.

### Accessing header fields

- [`allHTTPHeaderFields`](urlrequest/allhttpheaderfields.md) — A dictionary containing all of the HTTP header fields for a request.
- [`addValue(_:forHTTPHeaderField:)`](urlrequest/addvalue(__forhttpheaderfield_)~675336.md) — Adds a value to the header field.
- [`setValue(_:forHTTPHeaderField:)`](urlrequest/setvalue(__forhttpheaderfield_)~2fcf61.md) — Sets a value for the header field.
- [`value(forHTTPHeaderField:)`](urlrequest/value(forhttpheaderfield_)~4a6550.md) — Retrieves a header value.

### Controlling request behavior

- [`timeoutInterval`](urlrequest/timeoutinterval.md) — The timeout interval of the request.
- [`httpShouldHandleCookies`](urlrequest/httpshouldhandlecookies.md) — A Boolean value indicating whether cookies will be sent with and set for this request.
- [`httpShouldUsePipelining`](urlrequest/httpshouldusepipelining.md) — A Boolean value indicating whether the request should transmit before the previous response is received. *(deprecated)*
- [`allowsCellularAccess`](urlrequest/allowscellularaccess.md) — A Boolean value indicating whether the request is allowed to use the built-in cellular radios to satisfy the request.
- [`allowsPersistentDNS`](urlrequest/allowspersistentdns.md) — `true` if the request is allowed to store and use DNS answers, potentially beyond TTL expiry, in a persistent per-process cache, `false` otherwise. Defaults to `false`. This should only be set to `true` for hostnames whose resolutions ar...
- [`assumesHTTP3Capable`](urlrequest/assumeshttp3capable.md) — `true` if server endpoint is known to support HTTP/3. Enables QUIC racing without HTTP/3 service discovery. Defaults to `false`. The default may be `true` in a future OS update.
- [`cookiePartitionIdentifier`](urlrequest/cookiepartitionidentifier.md)
- [`requiresDNSSECValidation`](urlrequest/requiresdnssecvalidation.md) — `true` if the request is required to do DNSSEC validation during DNS lookup. `false` otherwise. Defaults to `false`.

### Supporting limited modes

- [`allowsConstrainedNetworkAccess`](urlrequest/allowsconstrainednetworkaccess.md) — A Boolean value that indicates whether the request may use the network when the user has specified Low Data Mode.
- [`allowsExpensiveNetworkAccess`](urlrequest/allowsexpensivenetworkaccess.md) — A Boolean value that indicates whether connections may use a network interface that the system considers expensive.

### Accessing the service type

- [`networkServiceType`](urlrequest/networkservicetype-swift.property.md) — The type of network service for all tasks within network sessions to enable Cellular Network Slicing.
- [`URLRequest.NetworkServiceType`](urlrequest/networkservicetype-swift.typealias.md) — An alias for the network service type.
- [`NSURLRequest.NetworkServiceType`](nsurlrequest/networkservicetype-swift.enum.md) — Constants that specify how a request uses network resources.

### Indicating the source of the request

- [`attribution`](urlrequest/attribution-swift.property.md) — The entity that initiates the network request.
- [`URLRequest.Attribution`](urlrequest/attribution-swift.typealias.md) — A type that indicates the entities that can make a network request.

### Using reference types

- [`NSURLRequest`](nsurlrequest.md) — A URL load request that is independent of protocol or URL scheme.
- [`NSMutableURLRequest`](nsmutableurlrequest.md) — A mutable URL load request that is independent of protocol or URL scheme.
- [`MutableURLRequest`](mutableurlrequest.md) *(deprecated)*

### Instance Properties

- [`allowsUltraConstrainedNetworkAccess`](urlrequest/allowsultraconstrainednetworkaccess.md) — `true` if the receiver is allowed to use an interface marked as ultra-constrained to satify the request, `false` otherwise.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Requests and responses

- [`NSURLRequest`](nsurlrequest.md) — A URL load request that is independent of protocol or URL scheme.
- [`NSMutableURLRequest`](nsmutableurlrequest.md) — A mutable URL load request that is independent of protocol or URL scheme.
- [`URLResponse`](urlresponse.md) — The metadata associated with the response to a URL load request, independent of protocol and URL scheme.
- [`HTTPURLResponse`](httpurlresponse.md) — The metadata associated with the response to an HTTP protocol URL load request.
