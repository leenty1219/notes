---
title: "HTTPURLResponse"
path: /documentation/foundation/httpurlresponse
url: https://developer.apple.com/documentation/foundation/httpurlresponse
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# HTTPURLResponse

*Class*

The metadata associated with the response to an HTTP protocol URL load request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HTTPURLResponse
```

## Overview

The [`HTTPURLResponse`](httpurlresponse.md) class is a subclass of [`URLResponse`](urlresponse.md) that provides methods for accessing information specific to HTTP protocol responses. Whenever you make HTTP URL load requests, any response objects you get back from the [`URLSession`](urlsession.md), [`NSURLConnection`](nsurlconnection.md), or [`NSURLDownload`](nsurldownload.md) class are instances of the [`HTTPURLResponse`](httpurlresponse.md) class.

## Topics

### Initializing a response object

- [`init(url:statusCode:httpVersion:headerFields:)`](httpurlresponse/init(url_statuscode_httpversion_headerfields_)-21j4x~d52645.md) — Initializes an HTTP URL response object with a status code, protocol version, and response headers.

### Getting HTTP response headers

- [`allHeaderFields`](httpurlresponse/allheaderfields.md) — All HTTP header fields of the response.
- [`value(forHTTPHeaderField:)`](httpurlresponse/value(forhttpheaderfield_)~4a6550.md) — Returns the value that corresponds to the given header field.

### Getting response status codes

- [`localizedString(forStatusCode:)`](httpurlresponse/localizedstring(forstatuscode_)~4bf9b1.md) — Returns a localized string corresponding to a specified HTTP status code.
- [`statusCode`](httpurlresponse/statuscode.md) — The response’s HTTP status code.

### Initializers

- [`init(URL:statusCode:HTTPVersion:headerFields:)`](httpurlresponse/init(url_statuscode_httpversion_headerfields_)-3kiww~c458ee.md)

## Relationships

### Inherits From

- [`URLResponse`](urlresponse.md) — The metadata associated with the response to a URL load request, independent of protocol and URL scheme.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Requests and responses

- [`URLRequest`](urlrequest.md) — A URL load request that is independent of protocol or URL scheme.
- [`NSURLRequest`](nsurlrequest.md) — A URL load request that is independent of protocol or URL scheme.
- [`NSMutableURLRequest`](nsmutableurlrequest.md) — A mutable URL load request that is independent of protocol or URL scheme.
- [`URLResponse`](urlresponse.md) — The metadata associated with the response to a URL load request, independent of protocol and URL scheme.
