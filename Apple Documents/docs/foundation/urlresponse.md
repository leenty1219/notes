---
title: "URLResponse"
path: /documentation/foundation/urlresponse
url: https://developer.apple.com/documentation/foundation/urlresponse
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# URLResponse

*Class*

The metadata associated with the response to a URL load request, independent of protocol and URL scheme.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class URLResponse
```

## Mentioned in

- [Processing URL session data task results with Combine](processing-url-session-data-task-results-with-combine.md)
- [Downloading files from websites](downloading-files-from-websites.md)

## Overview

The related [`HTTPURLResponse`](httpurlresponse.md) class is a commonly used subclass of [`URLResponse`](urlresponse.md) whose objects represent a response to an HTTP URL load request and store additional protocol-specific information such as the response headers. Whenever you make an HTTP request, the [`URLResponse`](urlresponse.md) object you get back is actually an instance of the [`HTTPURLResponse`](httpurlresponse.md) class.

> **Note**
>
>  [`URLResponse`](urlresponse.md) objects don’t contain the actual bytes representing the content of a URL. Instead, the data is returned either a piece at a time through delegate calls or in its entirety when the request completes, depending on the method and class used to initiate the request.
>
> Read [Fetching website data into memory](fetching-website-data-into-memory.md) to learn various ways to receive the content data from a URL load.

## Topics

### Creating a response

- [`init(url:mimeType:expectedContentLength:textEncodingName:)`](urlresponse/init(url_mimetype_expectedcontentlength_textencodingname_)-4s2s1~51b96b.md) — Creates an initialized [`URLResponse`](urlresponse.md) object with the URL, MIME type, length, and text encoding set to given values.

### Getting the response properties

- [`expectedContentLength`](urlresponse/expectedcontentlength.md) — The expected length of the response’s content.
- [`suggestedFilename`](urlresponse/suggestedfilename.md) — A suggested filename for the response data.
- [`mimeType`](urlresponse/mimetype.md) — The MIME type of the response.
- [`textEncodingName`](urlresponse/textencodingname.md) — The name of the text encoding provided by the response’s originating source.
- [`url`](urlresponse/url.md) — The URL for the response.

### Initializers

- [`init(URL:MIMEType:expectedContentLength:textEncodingName:)`](urlresponse/init(url_mimetype_expectedcontentlength_textencodingname_)-3n1n4~2e81c2.md)
- [`init(coder:)`](urlresponse/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`HTTPURLResponse`](httpurlresponse.md) — The metadata associated with the response to an HTTP protocol URL load request.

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
- [`HTTPURLResponse`](httpurlresponse.md) — The metadata associated with the response to an HTTP protocol URL load request.
