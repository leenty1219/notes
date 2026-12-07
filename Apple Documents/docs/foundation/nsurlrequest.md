---
title: "NSURLRequest"
path: /documentation/foundation/nsurlrequest
url: https://developer.apple.com/documentation/foundation/nsurlrequest
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLRequest

*Class*

A URL load request that is independent of protocol or URL scheme.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSURLRequest
```

## Overview

Use this type in Swift when you need reference semantics or other Foundation-specific behavior.

[`NSURLRequest`](nsurlrequest.md) encapsulates two essential properties of a load request: the URL to load and the policies used to load it. In addition, for HTTP and HTTPS requests, [`URLRequest`](urlrequest.md) includes the HTTP method (`GET`, `POST`, and so on) and the HTTP headers. Finally, custom protocols can support custom properties as explained in [Custom protocol properties](nsurlrequest.md#Custom-protocol-properties).

[`NSURLRequest`](nsurlrequest.md) only represents information about the request. Use other classes, such as [`URLSession`](urlsession.md), to send the request to a server. See [Fetching website data into memory](fetching-website-data-into-memory.md) and [Uploading data to a website](uploading-data-to-a-website.md) for an introduction to these techniques.

The mutable subclass of [`NSURLRequest`](nsurlrequest.md) is [`NSMutableURLRequest`](nsmutableurlrequest.md).

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`URLRequest`](urlrequest.md) structure, which bridges to the [`NSURLRequest`](nsurlrequest.md) class and its mutable subclass, [`NSMutableURLRequest`](nsmutableurlrequest.md). For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

### Reserved HTTP headers

The URL Loading System handles various aspects of the HTTP protocol for you (HTTP/1.1 persistent connections, proxies, authentication, and so on). As part of this support, the URL Loading System takes responsibility for certain HTTP headers:

- `Content-Length`
- `Authorization`
- `Connection`
- `Host`
- `Proxy-Authenticate`
- `Proxy-Authorization`
- `WWW-Authenticate`

If you set a value for one of these reserved headers, the system may ignore the value you set, or overwrite it with its own value, or simply not send it. Moreover, the exact behavior may change over time. To avoid confusing problems like this, do not set these headers directly.

The URL Loading System sets the `Content-Length` header based on whether the request body has a known length:

- If so, it uses the identity transfer encoding and sets the `Content-Length` header to that known length. You see this when you set the request body to a data object.
- If not, it uses the chunked transfer encoding and omits the `Content-Length` header. You see this when you set the request body to a stream.

### Custom protocol properties

If you implement a custom URL protocol by subclassing [`URLProtocol`](urlprotocol.md), and it needs protocol-specific properties, extend [`NSURLRequest`](nsurlrequest.md) with accessor methods for those custom properties. In your accessor methods, call [`property(forKey:in:)`](urlprotocol/property(forkey_in_)~2c2691.md) and [`setProperty(_:forKey:in:)`](urlprotocol/setproperty(__forkey_in_)~843a12.md) to associate property values with the request.

## Topics

### Creating requests

- [`init(url:)`](nsurlrequest/init(url_)-7dmpd~84dbd4.md) — Creates a URL request for a specified URL.
- [`init(url:cachePolicy:timeoutInterval:)`](nsurlrequest/init(url_cachepolicy_timeoutinterval_)-2giyj~00e326.md) — Creates a URL request with the specified URL, cache policy, and timeout values.

### Working with a cache policy

- [`cachePolicy`](nsurlrequest/cachepolicy-swift.property.md) — The request’s cache policy.
- [`NSURLRequest.CachePolicy`](nsurlrequest/cachepolicy-swift.enum.md) — The constants used to specify interaction with the cached responses.

### Accessing request components

- [`httpMethod`](nsurlrequest/httpmethod.md) — The HTTP request method.
- [`url`](nsurlrequest/url.md) — The URL being requested.
- [`httpBody`](nsurlrequest/httpbody.md) — The request body.
- [`httpBodyStream`](nsurlrequest/httpbodystream.md) — The request body as an input stream.
- [`mainDocumentURL`](nsurlrequest/maindocumenturl.md) — The main document URL associated with the request.

### Getting header fields

- [`allHTTPHeaderFields`](nsurlrequest/allhttpheaderfields.md) — A dictionary containing all of the HTTP header fields for a request.
- [`value(forHTTPHeaderField:)`](nsurlrequest/value(forhttpheaderfield_)~4a6550.md) — Returns the value of the specified HTTP header field.

### Controlling request behavior

- [`timeoutInterval`](nsurlrequest/timeoutinterval.md) — The request’s timeout interval, in seconds.
- [`httpShouldHandleCookies`](nsurlrequest/httpshouldhandlecookies.md) — A Boolean value that indicates whether the default cookie handling will be used for this request.
- [`httpShouldUsePipelining`](nsurlrequest/httpshouldusepipelining.md) — A Boolean value that indicates whether the request should continue transmitting data before receiving a response from an earlier transmission. *(deprecated)*
- [`allowsCellularAccess`](nsurlrequest/allowscellularaccess.md) — A Boolean value that indicates whether the request is allowed to use the cellular radio (if present).

### Supporting limited modes

- [`allowsConstrainedNetworkAccess`](nsurlrequest/allowsconstrainednetworkaccess.md) — A Boolean value that indicates whether connections may use the network when the user has specified Low Data Mode.
- [`allowsExpensiveNetworkAccess`](nsurlrequest/allowsexpensivenetworkaccess.md) — A Boolean value that indicates whether connections may use a network interface that the system considers expensive.

### Accessing the service type

- [`networkServiceType`](nsurlrequest/networkservicetype-swift.property.md) — The network service type of the request.
- [`NSURLRequest.NetworkServiceType`](nsurlrequest/networkservicetype-swift.enum.md) — Constants that specify how a request uses network resources.

### Supporting secure coding

- [`supportsSecureCoding`](nsurlrequest/supportssecurecoding.md) — A Boolean value indicating whether the [`NSURLRequest`](nsurlrequest.md) implements the [`NSSecureCoding`](nssecurecoding.md) protocol.

### Indicating the source of the request

- [`attribution`](nsurlrequest/attribution-swift.property.md) — The entity that initiates the network request.
- [`NSURLRequest.Attribution`](nsurlrequest/attribution-swift.enum.md) — The entities that can make a network request.

### Initializers

- [`init(URL:)`](nsurlrequest/init(url_)-9mck0~7aa71b.md)
- [`init(URL:)`](nsurlrequest/init(url_)-9plp8~a21c39.md)
- [`init(URL:cachePolicy:timeoutInterval:)`](nsurlrequest/init(url_cachepolicy_timeoutinterval_)-59r40~cfdde5.md)
- [`init(URL:cachePolicy:timeoutInterval:)`](nsurlrequest/init(url_cachepolicy_timeoutinterval_)-7xiv0~22eaeb.md)
- [`init(coder:)`](nsurlrequest/init(coder_)~4dd5ba.md)

### Instance Properties

- [`allowsPersistentDNS`](nsurlrequest/allowspersistentdns.md) — A Boolean value that indicates whether storing and usage of DNS answers in a persistent per-process cache is allowed.
- [`allowsUltraConstrainedNetworkAccess`](nsurlrequest/allowsultraconstrainednetworkaccess.md) — A Boolean value that indicates whether a connection created with this request is allowed to use network interfaces which have been marked as ultra constrained.
- [`assumesHTTP3Capable`](nsurlrequest/assumeshttp3capable.md) — A Boolean value that indicates whether the server is assumed to support HTTP/3.
- [`cookiePartitionIdentifier`](nsurlrequest/cookiepartitionidentifier.md)
- [`requiresDNSSECValidation`](nsurlrequest/requiresdnssecvalidation.md) — A Boolean value that indicates whether a request requires DNSSEC validation during DNS lookup.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSMutableURLRequest`](nsmutableurlrequest.md) — A mutable URL load request that is independent of protocol or URL scheme.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Requests and responses

- [`URLRequest`](urlrequest.md) — A URL load request that is independent of protocol or URL scheme.
- [`NSMutableURLRequest`](nsmutableurlrequest.md) — A mutable URL load request that is independent of protocol or URL scheme.
- [`URLResponse`](urlresponse.md) — The metadata associated with the response to a URL load request, independent of protocol and URL scheme.
- [`HTTPURLResponse`](httpurlresponse.md) — The metadata associated with the response to an HTTP protocol URL load request.
